//! SeaORM project-key migration (ADR-060).
//!
//! Moves this checkout's rows from legacy project ids to the canonical
//! registry id. A legacy id moves only when its rows prove they belong to the
//! checkout; an id shared with another repository, or one without evidence,
//! stays where it is and is reported.

use async_trait::async_trait;
use mcb_domain::error::Result;
use mcb_domain::ports::{
    CheckoutIdentity, ProjectKeyRepository, ProjectRekeyReport, ProjectRekeyRequest,
    UnownedProjectKey,
};
use mcb_utils::utils::vcs_context::parse_org_and_project_from_remote_url;
use sea_orm::sea_query::{Alias, Asterisk, Expr, ExprTrait, Func, Query};
use sea_orm::{
    ColumnTrait, ConnectionTrait, DatabaseConnection, DatabaseTransaction, DbErr, EntityName,
    EntityTrait, QueryFilter, TransactionTrait,
};

use super::common::db_error;
use crate::database::seaorm::entities::{
    observation, project, repository, session_summary, tool_call, worktree,
};

/// Every table whose `project_id` column holds the execution-context project
/// id. The migration moves exactly these; a schema test keeps the list equal
/// to the tables that carry the column, minus [`INDEX_NAMESPACE_TABLES`].
pub const PROJECT_SCOPED_TABLES: &[&str] = &[
    "agent_sessions",
    "branches",
    "error_patterns",
    "issue_labels",
    "observations",
    "plans",
    "project_decisions",
    "project_issues",
    "project_phases",
    "repositories",
    "session_summaries",
    "tool_calls",
    "workflow_sessions",
    "worktrees",
];

/// Tables whose `project_id` column holds the index namespace, not the
/// context project id; the migration never touches them.
pub const INDEX_NAMESPACE_TABLES: &[&str] = &["collections", "file_hashes"];

const PROJECT_ID: &str = "project_id";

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

#[async_trait]
impl ProjectKeyRepository for SeaOrmProjectKeyRepository {
    async fn rekey_project(&self, request: &ProjectRekeyRequest) -> Result<ProjectRekeyReport> {
        let request = request.clone();
        self.db
            .transaction::<_, ProjectRekeyReport, DbErr>(|txn| {
                Box::pin(async move { rekey(txn, &request).await })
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

async fn rekey(
    txn: &DatabaseTransaction,
    request: &ProjectRekeyRequest,
) -> std::result::Result<ProjectRekeyReport, DbErr> {
    let canonical = request.canonical_id.as_str();
    let mut report = ProjectRekeyReport::default();
    let mut owned = Vec::new();
    for key in request
        .legacy_ids
        .iter()
        .filter(|key| key.as_str() != canonical)
    {
        // Why the projects row counts: a key that holds only its
        // auto-created `projects` row still holds data.
        let rows = rows_under(txn, key).await? + u64::from(project_row_exists(txn, key).await?);
        if rows == 0 {
            continue;
        }
        match ownership(txn, key, &request.checkout).await? {
            Ok(()) => owned.push(key.clone()),
            Err(reason) => report.unowned.push(UnownedProjectKey {
                key: key.clone(),
                rows,
                reason,
            }),
        }
    }
    if owned.is_empty() {
        return Ok(report);
    }
    report.merged = rows_under(txn, canonical).await? > 0;
    for table in PROJECT_SCOPED_TABLES {
        let mut moved = 0;
        for key in &owned {
            let update = Query::update()
                .table(Alias::new(*table))
                .value(Alias::new(PROJECT_ID), canonical)
                .and_where(Expr::col(Alias::new(PROJECT_ID)).eq(key.as_str()))
                .to_owned();
            moved += txn.execute(&update).await?.rows_affected();
        }
        if moved > 0 {
            report.moved.insert((*table).to_owned(), moved);
        }
    }
    rekey_project_rows(txn, &owned, canonical, &mut report).await?;
    Ok(report)
}

/// Rows stored under `key` across the project-scoped tables.
async fn rows_under(txn: &DatabaseTransaction, key: &str) -> std::result::Result<u64, DbErr> {
    let mut total = 0;
    for table in PROJECT_SCOPED_TABLES {
        let count = Query::select()
            .expr(Func::count(Expr::col(Asterisk)))
            .from(Alias::new(*table))
            .and_where(Expr::col(Alias::new(PROJECT_ID)).eq(key))
            .to_owned();
        let row = txn.query_one(&count).await?;
        let rows: i64 = match row {
            Some(row) => row.try_get_by_index(0)?,
            None => 0,
        };
        total += u64::try_from(rows).unwrap_or_default();
    }
    Ok(total)
}

async fn project_row_exists(
    txn: &DatabaseTransaction,
    id: &str,
) -> std::result::Result<bool, DbErr> {
    Ok(project::Entity::find_by_id(id.to_owned())
        .one(txn)
        .await?
        .is_some())
}

/// Whether the rows under `key` prove they belong to `checkout`: at least one
/// row names its repository id, workspace root or origin, and none names
/// another repository. `Err` carries the reason ownership is not proven.
async fn ownership(
    txn: &DatabaseTransaction,
    key: &str,
    checkout: &CheckoutIdentity,
) -> std::result::Result<std::result::Result<(), String>, DbErr> {
    let mut mine = false;
    let mut foreign = Vec::new();
    let mut repo_id = |seen: Option<String>| match (seen, checkout.repo_id.as_deref()) {
        (Some(seen), Some(own)) if seen == own => mine = true,
        (Some(seen), Some(_)) => foreign.push(format!("repo_id {seen}")),
        _ => {}
    };
    for row in session_summary::Entity::find()
        .filter(session_summary::Column::ProjectId.eq(key))
        .all(txn)
        .await?
    {
        repo_id(row.repo_id);
    }
    for row in tool_call::Entity::find()
        .filter(tool_call::Column::ProjectId.eq(key))
        .all(txn)
        .await?
    {
        repo_id(row.repo_id);
    }
    for row in observation::Entity::find()
        .filter(observation::Column::ProjectId.eq(key))
        .all(txn)
        .await?
    {
        let seen = row
            .metadata
            .as_deref()
            .and_then(|metadata| serde_json::from_str::<serde_json::Value>(metadata).ok())
            .and_then(|metadata| metadata.get("repo_id")?.as_str().map(str::to_owned));
        repo_id(seen);
    }
    for row in repository::Entity::find()
        .filter(repository::Column::ProjectId.eq(key))
        .all(txn)
        .await?
    {
        if checkout.workspace_root.as_deref() == Some(row.local_path.as_str()) {
            mine = true;
        }
        match (origin_path(&row.url), checkout.origin_path.as_deref()) {
            (Some(seen), Some(own)) if seen == own => mine = true,
            (Some(seen), _) => foreign.push(format!("origin {seen}")),
            _ => {}
        }
    }
    for row in worktree::Entity::find()
        .filter(worktree::Column::ProjectId.eq(key))
        .all(txn)
        .await?
    {
        if checkout.workspace_root.as_deref() == Some(row.path.as_str()) {
            mine = true;
        }
    }
    Ok(if !foreign.is_empty() {
        foreign.sort();
        foreign.dedup();
        Err(format!("rows also name {}", foreign.join(", ")))
    } else if mine {
        Ok(())
    } else {
        Err("no row names this checkout's repository id, workspace root or origin".to_owned())
    })
}

/// Lowercased `owner/repo` path of a remote, the form `CheckoutIdentity`
/// carries.
fn origin_path(remote: &str) -> Option<String> {
    parse_org_and_project_from_remote_url(remote)
        .map(|(owner, repo)| format!("{owner}/{repo}").to_ascii_lowercase())
}

/// Moves the auto-created `projects` row of the first owned legacy id, in
/// request order, when no canonical row exists. Every other owned legacy row
/// stays and is reported; nothing that was not moved is deleted.
async fn rekey_project_rows(
    txn: &DatabaseTransaction,
    owned: &[String],
    canonical: &str,
    report: &mut ProjectRekeyReport,
) -> std::result::Result<(), DbErr> {
    let mut canonical_exists = project_row_exists(txn, canonical).await?;
    if canonical_exists {
        report.merged = true;
    }
    for key in owned {
        if !project_row_exists(txn, key).await? {
            continue;
        }
        if canonical_exists {
            report.kept_legacy_projects.push(key.clone());
            continue;
        }
        project::Entity::update_many()
            .col_expr(project::Column::Id, Expr::value(canonical))
            .filter(project::Column::Id.eq(key.as_str()))
            .exec(txn)
            .await?;
        report
            .moved
            .insert(project::Entity.table_name().to_owned(), 1);
        canonical_exists = true;
    }
    Ok(())
}
