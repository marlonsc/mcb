//! SeaORM project-key migration (ADR-060).
//!
//! Moves the rows of every table keyed by the execution-context project id
//! from legacy ids to the canonical registry id. The index tables
//! (`collections`, `file_hashes`) are keyed by the index namespace, not by
//! the context project id, and are not touched.

use async_trait::async_trait;
use mcb_domain::error::Result;
use mcb_domain::ports::{ProjectKeyRepository, ProjectRekeyReport};
use sea_orm::sea_query::Expr;
use sea_orm::{
    ColumnTrait, DatabaseConnection, DbErr, EntityName, EntityTrait, PaginatorTrait, QueryFilter,
    TransactionTrait,
};

use super::common::db_error;
use crate::database::seaorm::entities::{
    agent_session, branch, error_pattern, issue_label, observation, plan, project,
    project_decision, project_issue, project_phase, repository, session_summary, tool_call,
    worktree,
};

/// SeaORM-backed project-key migration.
pub struct SeaOrmProjectKeyRepository {
    db: DatabaseConnection,
}

impl SeaOrmProjectKeyRepository {
    /// Creates a project-key migration over `db`.
    #[must_use]
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

/// Counts the canonical rows, then moves the legacy rows, of each entity.
macro_rules! rekey_tables {
    ($txn:expr, $legacy:expr, $canonical:expr, $report:expr, [$($entity:ident),+ $(,)?]) => {
        $(
            if $entity::Entity::find()
                .filter($entity::Column::ProjectId.eq($canonical))
                .count($txn)
                .await?
                > 0
            {
                $report.merged = true;
            }
            let moved = $entity::Entity::update_many()
                .col_expr($entity::Column::ProjectId, Expr::value($canonical))
                .filter($entity::Column::ProjectId.is_in($legacy.iter().map(String::as_str)))
                .exec($txn)
                .await?
                .rows_affected;
            if moved > 0 {
                $report
                    .moved
                    .insert($entity::Entity.table_name().to_owned(), moved);
            }
        )+
    };
}

#[async_trait]
impl ProjectKeyRepository for SeaOrmProjectKeyRepository {
    async fn rekey_project(
        &self,
        legacy_ids: &[String],
        canonical_id: &str,
    ) -> Result<ProjectRekeyReport> {
        let legacy: Vec<String> = legacy_ids
            .iter()
            .filter(|id| id.as_str() != canonical_id)
            .cloned()
            .collect();
        if legacy.is_empty() {
            return Ok(ProjectRekeyReport::default());
        }
        let canonical = canonical_id.to_owned();
        self.db
            .transaction::<_, ProjectRekeyReport, DbErr>(|txn| {
                Box::pin(async move {
                    let mut report = ProjectRekeyReport::default();
                    rekey_tables!(
                        txn,
                        legacy,
                        canonical.as_str(),
                        report,
                        [
                            agent_session,
                            branch,
                            error_pattern,
                            issue_label,
                            observation,
                            plan,
                            project_decision,
                            project_issue,
                            project_phase,
                            repository,
                            session_summary,
                            tool_call,
                            worktree,
                        ]
                    );
                    rekey_project_rows(txn, &legacy, &canonical, &mut report).await?;
                    Ok(report)
                })
            })
            .await
            .map_err(|error| match error {
                sea_orm::TransactionError::Connection(e)
                | sea_orm::TransactionError::Transaction(e) => {
                    db_error("Project-key migration (ADR-060)")(e)
                }
            })
    }
}

/// Moves the auto-created `projects` row keyed by a legacy id. When the
/// canonical row already exists the legacy rows stay, untouched, and are
/// reported: they hold no data that was moved.
async fn rekey_project_rows(
    txn: &sea_orm::DatabaseTransaction,
    legacy: &[String],
    canonical: &str,
    report: &mut ProjectRekeyReport,
) -> std::result::Result<(), DbErr> {
    let existing: Vec<String> = project::Entity::find()
        .filter(project::Column::Id.is_in(legacy.iter().map(String::as_str)))
        .all(txn)
        .await?
        .into_iter()
        .map(|row| row.id)
        .collect();
    let canonical_exists = project::Entity::find_by_id(canonical.to_owned())
        .one(txn)
        .await?
        .is_some();
    let mut legacy_rows = existing.into_iter();
    if canonical_exists {
        report.merged = true;
    } else if let Some(first) = legacy_rows.next() {
        project::Entity::update_many()
            .col_expr(project::Column::Id, Expr::value(canonical))
            .filter(project::Column::Id.eq(first.as_str()))
            .exec(txn)
            .await?;
        report
            .moved
            .insert(project::Entity.table_name().to_owned(), 1);
    }
    report.kept_legacy_projects.extend(legacy_rows);
    Ok(())
}
