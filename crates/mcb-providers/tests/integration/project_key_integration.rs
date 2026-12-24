//! Project-key migration integration tests (ADR-060).
//!
//! Each test migrates a fresh SQLite database, writes data through the public
//! repository ports (or, for the per-table coverage, one row per table built
//! from the schema), runs the migration through its port and reads back.

use std::collections::BTreeSet;

use mcb_domain::entities::memory::{Observation, ObservationMetadata, ObservationType};
use mcb_domain::ports::{
    CheckoutIdentity, MemoryRepository, ProjectCrudRepository, ProjectKeyRepository,
    ProjectRekeyRequest,
};
use mcb_domain::utils::tests::utils::TestResult;
use mcb_domain::value_objects::ObservationId;
use mcb_providers::database::seaorm::repos::project_key::{
    INDEX_NAMESPACE_TABLES, PROJECT_SCOPED_TABLES,
};
use mcb_providers::database::seaorm::repos::{
    SeaOrmObservationRepository, SeaOrmProjectKeyRepository, SeaOrmProjectRepository,
};
use mcb_utils::constants::values::DEFAULT_ORG_ID;
use mcb_utils::utils::id::compute_content_hash;
use rstest::rstest;
use sea_orm::{ConnectionTrait, Database, DatabaseConnection, Statement};

const LEGACY: &str = "mcb";
const CANONICAL: &str = "marlonsc/mcb";
const OUR_REPO: &str = "repo-ours";
const OTHER_REPO: &str = "repo-other";
const LEGACY_OBS: &str = "11111111-1111-1111-1111-111111111111";
const CANONICAL_OBS: &str = "22222222-2222-2222-2222-222222222222";
const FOREIGN_OBS: &str = "33333333-3333-3333-3333-333333333333";

struct Stores {
    db: DatabaseConnection,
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
        keys: SeaOrmProjectKeyRepository::new(db.clone()),
        db,
    })
}

fn request(legacy: &[&str]) -> ProjectRekeyRequest {
    ProjectRekeyRequest {
        legacy_ids: legacy.iter().map(|id| (*id).to_owned()).collect(),
        canonical_id: CANONICAL.to_owned(),
        checkout: CheckoutIdentity {
            repo_id: Some(OUR_REPO.to_owned()),
            workspace_root: Some("/work/mcb".to_owned()),
            origin_path: Some(CANONICAL.to_owned()),
        },
    }
}

fn observation(id: &str, project_id: &str, repo_id: Option<&str>) -> Observation {
    let content = format!("fact {id}");
    Observation {
        id: id.to_owned(),
        project_id: project_id.to_owned(),
        org_id: DEFAULT_ORG_ID.to_owned(),
        content_hash: compute_content_hash(&content),
        content,
        tags: Vec::new(),
        r#type: ObservationType::Context,
        metadata: ObservationMetadata {
            id: format!("meta-{id}"),
            session_id: None,
            repo_id: repo_id.map(str::to_owned),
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

async fn rows(db: &DatabaseConnection, table: &str, project_id: &str) -> TestResult<i64> {
    let row = db
        .query_one_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            format!("SELECT COUNT(*) FROM {table} WHERE project_id = ?"),
            [project_id.into()],
        ))
        .await?
        .ok_or("count row")?;
    Ok(row.try_get_by_index(0)?)
}

#[rstest]
#[tokio::test]
async fn owned_legacy_data_moves_to_the_canonical_id() -> TestResult {
    let stores = stores().await?;
    stores
        .memory
        .store_observation(&observation(LEGACY_OBS, LEGACY, Some(OUR_REPO)))
        .await?;

    let report = stores.keys.rekey_project(&request(&[LEGACY])).await?;

    assert_eq!(project_of(&stores, LEGACY_OBS).await?, CANONICAL);
    assert_eq!(report.moved.get("observations"), Some(&1));
    assert_eq!(report.moved.get("projects"), Some(&1));
    assert!(!report.merged);
    assert!(report.unowned.is_empty());
    assert!(
        stores
            .projects
            .get_by_id(DEFAULT_ORG_ID, CANONICAL)
            .await
            .is_ok()
    );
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
        .store_observation(&observation(LEGACY_OBS, LEGACY, Some(OUR_REPO)))
        .await?;
    stores.keys.rekey_project(&request(&[LEGACY])).await?;

    let rerun = stores.keys.rekey_project(&request(&[LEGACY])).await?;

    assert_eq!(rerun.total(), 0);
    assert!(rerun.kept_legacy_projects.is_empty());
    assert!(rerun.unowned.is_empty());
    assert_eq!(project_of(&stores, LEGACY_OBS).await?, CANONICAL);
    Ok(())
}

#[rstest]
#[tokio::test]
async fn both_ids_populated_merge_without_loss() -> TestResult {
    let stores = stores().await?;
    stores
        .memory
        .store_observation(&observation(LEGACY_OBS, LEGACY, Some(OUR_REPO)))
        .await?;
    stores
        .memory
        .store_observation(&observation(CANONICAL_OBS, CANONICAL, Some(OUR_REPO)))
        .await?;

    let report = stores.keys.rekey_project(&request(&[LEGACY])).await?;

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

/// A basename shared with another repository is never claimed.
#[rstest]
#[tokio::test]
async fn legacy_id_shared_with_another_repository_is_not_moved() -> TestResult {
    let stores = stores().await?;
    stores
        .memory
        .store_observation(&observation(LEGACY_OBS, LEGACY, Some(OUR_REPO)))
        .await?;
    stores
        .memory
        .store_observation(&observation(FOREIGN_OBS, LEGACY, Some(OTHER_REPO)))
        .await?;

    let report = stores.keys.rekey_project(&request(&[LEGACY])).await?;

    assert_eq!(report.total(), 0);
    assert_eq!(report.unowned.len(), 1);
    assert_eq!(report.unowned[0].key, LEGACY);
    assert!(report.unowned[0].reason.contains(OTHER_REPO));
    assert_eq!(project_of(&stores, LEGACY_OBS).await?, LEGACY);
    assert_eq!(project_of(&stores, FOREIGN_OBS).await?, LEGACY);
    Ok(())
}

/// Rows that name no repository at all cannot prove ownership.
#[rstest]
#[tokio::test]
async fn legacy_id_without_ownership_evidence_is_not_moved() -> TestResult {
    let stores = stores().await?;
    stores
        .memory
        .store_observation(&observation(LEGACY_OBS, LEGACY, None))
        .await?;

    let report = stores.keys.rekey_project(&request(&[LEGACY])).await?;

    assert_eq!(report.total(), 0);
    assert_eq!(report.unowned.len(), 1);
    assert_eq!(project_of(&stores, LEGACY_OBS).await?, LEGACY);
    Ok(())
}

/// With several owned legacy `projects` rows and no canonical row, the first
/// id in request order moves and the others stay, reported.
#[rstest]
#[tokio::test]
async fn first_owned_legacy_projects_row_takes_precedence() -> TestResult {
    let stores = stores().await?;
    stores
        .memory
        .store_observation(&observation(LEGACY_OBS, LEGACY, Some(OUR_REPO)))
        .await?;
    stores
        .memory
        .store_observation(&observation(CANONICAL_OBS, "sub", Some(OUR_REPO)))
        .await?;

    let report = stores
        .keys
        .rekey_project(&request(&[LEGACY, "sub"]))
        .await?;

    assert_eq!(report.moved.get("projects"), Some(&1));
    assert_eq!(report.kept_legacy_projects, vec!["sub".to_owned()]);
    assert!(
        stores
            .projects
            .get_by_id(DEFAULT_ORG_ID, CANONICAL)
            .await
            .is_ok()
    );
    assert!(
        stores
            .projects
            .get_by_id(DEFAULT_ORG_ID, LEGACY)
            .await
            .is_err()
    );
    assert!(
        stores
            .projects
            .get_by_id(DEFAULT_ORG_ID, "sub")
            .await
            .is_ok()
    );
    Ok(())
}

/// Every table the migration owns moves, built from the schema itself.
#[rstest]
#[tokio::test]
async fn every_project_scoped_table_moves() -> TestResult {
    let stores = stores().await?;
    // Ownership evidence for the legacy key.
    stores
        .memory
        .store_observation(&observation(LEGACY_OBS, LEGACY, Some(OUR_REPO)))
        .await?;
    for table in PROJECT_SCOPED_TABLES {
        if *table != "observations" {
            insert_schema_row(&stores.db, table, LEGACY).await?;
        }
    }

    let report = stores.keys.rekey_project(&request(&[LEGACY])).await?;

    assert!(report.unowned.is_empty(), "{:?}", report.unowned);
    for table in PROJECT_SCOPED_TABLES {
        assert_eq!(
            rows(&stores.db, table, LEGACY).await?,
            0,
            "{table} legacy rows"
        );
        assert_eq!(
            rows(&stores.db, table, CANONICAL).await?,
            1,
            "{table} moved rows"
        );
        assert_eq!(report.moved.get(*table), Some(&1), "{table} reported");
    }
    Ok(())
}

/// The migrated table list is complete: every table carrying `project_id` is
/// either moved or declared an index-namespace table.
#[rstest]
#[tokio::test]
async fn every_table_with_project_id_is_classified() -> TestResult {
    let stores = stores().await?;
    let found: BTreeSet<String> = stores
        .db
        .query_all_raw(Statement::from_string(
            stores.db.get_database_backend(),
            "SELECT m.name FROM sqlite_master m JOIN pragma_table_info(m.name) p \
             WHERE m.type = 'table' AND p.name = 'project_id'",
        ))
        .await?
        .into_iter()
        .map(|row| row.try_get_by_index::<String>(0))
        .collect::<Result<_, _>>()?;
    let declared: BTreeSet<String> = PROJECT_SCOPED_TABLES
        .iter()
        .chain(INDEX_NAMESPACE_TABLES)
        .map(|table| (*table).to_owned())
        .collect();
    assert_eq!(found, declared);
    Ok(())
}

/// One row of `table` under `project_id`, every NOT NULL column filled from
/// its declared type.
async fn insert_schema_row(db: &DatabaseConnection, table: &str, project_id: &str) -> TestResult {
    let columns = db
        .query_all_raw(Statement::from_string(
            db.get_database_backend(),
            format!("SELECT name, type, \"notnull\", pk FROM pragma_table_info('{table}')"),
        ))
        .await?;
    let mut names = Vec::new();
    let mut values: Vec<sea_orm::Value> = Vec::new();
    for column in columns {
        let name: String = column.try_get_by_index(0)?;
        let kind: String = column.try_get_by_index(1)?;
        let not_null: i64 = column.try_get_by_index(2)?;
        let pk: i64 = column.try_get_by_index(3)?;
        let value: sea_orm::Value = if name == "project_id" {
            project_id.into()
        } else if not_null == 0 && pk == 0 {
            continue;
        } else if kind.eq_ignore_ascii_case("INTEGER") {
            1_i64.into()
        } else {
            format!("{table}-{name}").into()
        };
        names.push(name);
        values.push(value);
    }
    let placeholders = vec!["?"; names.len()].join(", ");
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        format!(
            "INSERT INTO {table} ({}) VALUES ({placeholders})",
            names.join(", ")
        ),
        values,
    ))
    .await?;
    Ok(())
}

/// A legacy id that holds only its `projects` row is reported with that row,
/// never as holding nothing.
#[rstest]
#[tokio::test]
async fn legacy_id_with_only_a_projects_row_reports_it() -> TestResult {
    let stores = stores().await?;
    stores
        .db
        .execute_raw(Statement::from_sql_and_values(
            stores.db.get_database_backend(),
            "INSERT INTO projects (id, org_id, name, path, created_at, updated_at) \
             VALUES (?, ?, ?, ?, 1, 1)",
            [
                LEGACY.into(),
                DEFAULT_ORG_ID.into(),
                format!("Project {LEGACY}").into(),
                LEGACY.into(),
            ],
        ))
        .await?;

    let report = stores.keys.rekey_project(&request(&[LEGACY])).await?;

    assert_eq!(report.total(), 0);
    assert_eq!(report.unowned.len(), 1);
    assert_eq!(report.unowned[0].key, LEGACY);
    assert_eq!(report.unowned[0].rows, 1);
    assert!(
        stores
            .projects
            .get_by_id(DEFAULT_ORG_ID, LEGACY)
            .await
            .is_ok()
    );
    Ok(())
}
