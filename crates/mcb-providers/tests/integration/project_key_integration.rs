//! Project-key migration integration tests (ADR-060).
//!
//! Data is written and read back through the public repository ports on a
//! migrated SQLite database; the migration runs through its own port.

use mcb_domain::entities::memory::{Observation, ObservationMetadata, ObservationType};
use mcb_domain::ports::{MemoryRepository, ProjectCrudRepository, ProjectKeyRepository};
use mcb_domain::utils::tests::utils::TestResult;
use mcb_domain::value_objects::ObservationId;
use mcb_providers::database::seaorm::repos::{
    SeaOrmObservationRepository, SeaOrmProjectKeyRepository, SeaOrmProjectRepository,
};
use mcb_utils::constants::values::DEFAULT_ORG_ID;
use mcb_utils::utils::id::compute_content_hash;
use rstest::rstest;
use sea_orm::Database;

const LEGACY: &str = "mcb";
const CANONICAL: &str = "marlonsc/mcb";

struct Stores {
    memory: SeaOrmObservationRepository,
    projects: SeaOrmProjectRepository,
    keys: SeaOrmProjectKeyRepository,
}

async fn stores() -> TestResult<Stores> {
    let db = Database::connect(mcb_utils::constants::SQLITE_MEMORY_DSN).await?;
    mcb_domain::registry::database::migrate_up(Box::new(db.clone()), None).await?;
    Ok(Stores {
        memory: SeaOrmObservationRepository::new(db.clone()),
        projects: SeaOrmProjectRepository::new(db.clone()),
        keys: SeaOrmProjectKeyRepository::new(db),
    })
}

fn observation(id: &str, project_id: &str, content: &str) -> Observation {
    Observation {
        id: id.to_owned(),
        project_id: project_id.to_owned(),
        org_id: DEFAULT_ORG_ID.to_owned(),
        content: content.to_owned(),
        content_hash: compute_content_hash(content),
        tags: Vec::new(),
        r#type: ObservationType::Context,
        metadata: ObservationMetadata {
            id: format!("meta-{id}"),
            session_id: None,
            repo_id: None,
            file_path: None,
            branch: None,
            commit: None,
            execution: None,
            quality_gate: None,
            origin_context: None,
        },
        created_at: 1,
        embedding_id: None,
    }
}

async fn project_of(stores: &Stores, id: &str) -> TestResult<String> {
    let stored = stores
        .memory
        .get_observation(DEFAULT_ORG_ID, &ObservationId::from_string(id))
        .await?
        .ok_or_else(|| format!("observation {id} is missing"))?;
    Ok(stored.project_id)
}

const LEGACY_OBS: &str = "11111111-1111-1111-1111-111111111111";
const CANONICAL_OBS: &str = "22222222-2222-2222-2222-222222222222";

#[rstest]
#[tokio::test]
async fn legacy_data_moves_to_the_canonical_id() -> TestResult {
    let stores = stores().await?;
    stores
        .memory
        .store_observation(&observation(LEGACY_OBS, LEGACY, "legacy fact"))
        .await?;

    let report = stores
        .keys
        .rekey_project(&[LEGACY.to_owned()], CANONICAL)
        .await?;

    assert_eq!(project_of(&stores, LEGACY_OBS).await?, CANONICAL);
    assert_eq!(report.moved.get("observations"), Some(&1));
    assert_eq!(report.moved.get("projects"), Some(&1));
    assert!(!report.merged);
    let project = stores.projects.get_by_id(DEFAULT_ORG_ID, CANONICAL).await?;
    assert_eq!(project.id, CANONICAL);
    assert!(
        stores
            .projects
            .get_by_id(DEFAULT_ORG_ID, LEGACY)
            .await
            .is_err()
    );
    Ok(())
}

#[rstest]
#[tokio::test]
async fn rerunning_the_migration_moves_nothing() -> TestResult {
    let stores = stores().await?;
    stores
        .memory
        .store_observation(&observation(LEGACY_OBS, LEGACY, "legacy fact"))
        .await?;
    stores
        .keys
        .rekey_project(&[LEGACY.to_owned()], CANONICAL)
        .await?;

    let rerun = stores
        .keys
        .rekey_project(&[LEGACY.to_owned()], CANONICAL)
        .await?;

    assert_eq!(rerun.total(), 0);
    assert!(rerun.kept_legacy_projects.is_empty());
    assert_eq!(project_of(&stores, LEGACY_OBS).await?, CANONICAL);
    Ok(())
}

#[rstest]
#[tokio::test]
async fn both_ids_populated_merge_without_loss() -> TestResult {
    let stores = stores().await?;
    stores
        .memory
        .store_observation(&observation(LEGACY_OBS, LEGACY, "legacy fact"))
        .await?;
    stores
        .memory
        .store_observation(&observation(CANONICAL_OBS, CANONICAL, "canonical fact"))
        .await?;

    let report = stores
        .keys
        .rekey_project(&[LEGACY.to_owned()], CANONICAL)
        .await?;

    assert!(report.merged);
    assert_eq!(report.moved.get("observations"), Some(&1));
    assert_eq!(report.kept_legacy_projects, vec![LEGACY.to_owned()]);
    assert_eq!(project_of(&stores, LEGACY_OBS).await?, CANONICAL);
    assert_eq!(project_of(&stores, CANONICAL_OBS).await?, CANONICAL);
    // The legacy projects row held no moved data, so it stays.
    assert!(
        stores
            .projects
            .get_by_id(DEFAULT_ORG_ID, LEGACY)
            .await
            .is_ok()
    );
    Ok(())
}
