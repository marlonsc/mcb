//! Tests for public session MCP tools.
//!
//! Tools: `start_session`, `get_session`, `list_sessions`, `summarize_session`

use super::common::{call_tool, cleanup_temp_dbs, create_client, shutdown_client};
use mcb_domain::entities::memory::SessionSummary;
use mcb_domain::registry::database::{
    DatabaseProviderConfig, resolve_database_provider, resolve_database_repositories,
};
use mcb_domain::utils::tests::mcp_assertions::{assert_tool_error, extract_text, is_error};
use mcb_domain::utils::tests::utils::TestResult;
use mcb_providers as _;
use mcb_utils::constants::{DEFAULT_DATABASE_PROVIDER, DEFAULT_NAMESPACE, DEFAULT_ORG_ID};
use rstest::rstest;
use serde_json::json;

#[rstest]
#[tokio::test]
async fn test_session_list() -> TestResult {
    let client = create_client().await?;
    let result = call_tool(&client, "list_sessions", serde_json::json!({"limit": 10})).await?;
    assert!(!is_error(&result), "session list should not error");
    assert!(
        !extract_text(&result).is_empty(),
        "session list should return a response"
    );
    shutdown_client(client).await;
    cleanup_temp_dbs();
    Ok(())
}

#[rstest]
#[tokio::test]
async fn test_session_create() -> TestResult {
    let client = create_client().await?;
    let result = call_tool(
        &client,
        "start_session",
        serde_json::json!({
            "agent_type": "explore", "data": {"model": "test-model"}
        }),
    )
    .await?;
    assert!(
        !is_error(&result),
        "auto-context should provide project_id and create session should succeed"
    );
    shutdown_client(client).await;
    cleanup_temp_dbs();
    Ok(())
}

#[rstest]
#[tokio::test]
async fn test_session_get_nonexistent() -> TestResult {
    let client = create_client().await?;
    let result = call_tool(
        &client,
        "get_session",
        serde_json::json!({
            "session_id": "00000000-0000-0000-0000-000000000099"
        }),
    )
    .await;
    assert_tool_error(result, &["not found", "error"]);
    shutdown_client(client).await;
    cleanup_temp_dbs();
    Ok(())
}

#[rstest]
#[case::historical_uuid(DEFAULT_ORG_ID, "DEFAULT_ORG_ID")]
#[case::literal_name("DEFAULT_ORG_ID", DEFAULT_ORG_ID)]
#[tokio::test]
async fn test_session_summarize_persisted_summary(
    #[case] owner: &str,
    #[case] other: &str,
) -> TestResult {
    let client = create_client().await?;
    // store_memory exposes observations only. Seed a historical summary through
    // the same repository and SQLite file used by the stdio server.
    let config = DatabaseProviderConfig::new("sqlite").with_path(client.db_path.clone());
    let db = resolve_database_provider(&config).await?;
    let repos =
        resolve_database_repositories(DEFAULT_DATABASE_PROVIDER, db, DEFAULT_NAMESPACE.into())?;
    let summary = SessionSummary {
        id: uuid::Uuid::new_v4().to_string(),
        project_id: "summary-project".to_owned(),
        org_id: owner.to_owned(),
        session_id: uuid::Uuid::new_v4().to_string(),
        topics: vec!["architecture".to_owned()],
        decisions: vec!["reuse the memory port".to_owned()],
        next_steps: vec!["verify isolation".to_owned()],
        key_files: vec!["session_tests.rs".to_owned()],
        origin_context: None,
        created_at: 1_700_300_001,
    };
    repos.memory.store_session_summary(&summary).await?;
    drop(repos);

    let mut args = json!({"session_id": summary.session_id});
    let implicit = call_tool(&client, "summarize_session", args.clone()).await?;
    args["org_id"] = json!(owner);
    let found = call_tool(&client, "summarize_session", args.clone()).await?;
    args["org_id"] = json!(other);
    let denied = call_tool(&client, "summarize_session", args).await?;
    shutdown_client(client).await;

    assert!(!is_error(&found), "{}", extract_text(&found));
    let body: serde_json::Value = serde_json::from_str(&extract_text(&found))?;
    assert_eq!(body["session_id"], summary.session_id);
    assert_eq!(body["topics"], json!(summary.topics));
    assert_eq!(body["decisions"], json!(summary.decisions));
    assert_eq!(body["next_steps"], json!(summary.next_steps));
    assert_eq!(body["key_files"], json!(summary.key_files));
    assert_eq!(body["created_at"], summary.created_at);
    for result in [implicit, denied] {
        assert!(is_error(&result));
        assert_eq!(extract_text(&result), "Session summary not found");
    }
    Ok(())
}

#[rstest]
#[tokio::test]
async fn test_session_summarize_without_id() -> TestResult {
    let client = create_client().await?;
    let result = call_tool(&client, "summarize_session", serde_json::json!({})).await;
    assert_tool_error(result, &["session", "summary", "not found"]);
    shutdown_client(client).await;
    cleanup_temp_dbs();
    Ok(())
}

#[rstest]
#[tokio::test]
async fn test_start_session_requires_data() -> TestResult {
    let client = create_client().await?;
    let result = call_tool(
        &client,
        "start_session",
        serde_json::json!({"agent_type": "explore"}),
    )
    .await;
    assert_tool_error(result, &["data", "payload"]);
    shutdown_client(client).await;
    cleanup_temp_dbs();
    Ok(())
}
