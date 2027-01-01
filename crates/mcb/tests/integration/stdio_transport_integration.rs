//! Stdio Transport Integration Tests
//!
//! End-to-end tests for the stdio transport mode used by Claude Code.
//! These tests spawn the actual mcb binary and communicate via the rmcp client API.
//!
//! Critical for preventing regressions in MCP protocol communication:
//! - Log pollution (ANSI codes in stdout)
//! - JSON-RPC message framing
//! - Protocol handshake
//!
//! Run with: `cargo test -p mcb --test integration stdio_transport`

use crate::mcp_commands::common::{
    STARTUP_TIMEOUT, call_tool, cleanup_temp_dbs, create_test_command,
};
use mcb_domain::utils::tests::http_mcp::initialize_request;
use mcb_domain::utils::tests::utils::TestResult;
use rmcp::model::{ErrorCode, InitializeResult, JsonRpcResponse};
use rmcp::service::{QuitReason, RunningService};
use rmcp::transport::child_process::TokioChildProcess;
use rmcp::{RoleClient, ServiceError, ServiceExt};
use rstest::rstest;
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;
use tokio::time::timeout;

/// Runs before the process lock is released, including on timeout or panic.
struct TestDatabases;

impl Drop for TestDatabases {
    fn drop(&mut self) {
        cleanup_temp_dbs();
    }
}

async fn with_stdio<T>(test: impl AsyncFnOnce(Command) -> TestResult<T>) -> TestResult<T> {
    let _lock = crate::process_lock::ProcessLock::acquire()?;
    let _databases = TestDatabases;
    let (mut command, _) = create_test_command();
    command.kill_on_drop(true);
    timeout(STARTUP_TIMEOUT, test(command)).await?
}

async fn run_stdio_test(
    test: impl AsyncFnOnce(&RunningService<RoleClient, ()>) -> TestResult,
) -> TestResult<String> {
    with_stdio(async |command| {
        let (transport, stderr) = TokioChildProcess::builder(command)
            .stderr(Stdio::piped())
            .spawn()?;
        let mut stderr = stderr.ok_or("Missing child stderr pipe")?;
        let mut logs = String::new();
        let exchange = async {
            let client = ().serve(transport).await?;
            let result = test(&client).await;
            let shutdown = client.cancel().await;
            result?;
            match shutdown? {
                QuitReason::Cancelled => Ok(()),
                QuitReason::JoinError(error) => Err(Box::new(error) as Box<dyn std::error::Error>),
                QuitReason::Closed => Err("MCP closed before cancellation".into()),
                reason => Err(format!("Unexpected MCP shutdown: {reason:?}").into()),
            }
        };
        let (result, drained) = tokio::join!(exchange, stderr.read_to_string(&mut logs));
        result?;
        drained?;
        Ok(logs)
    })
    .await
}

// =============================================================================
// STDOUT PURITY TESTS - Prevent regression of commit ffbe441
// =============================================================================

/// Test that stdout contains no ANSI escape codes (log pollution)
///
/// This prevents regression of the fix in commit ffbe441 where ANSI color codes
/// from logging were polluting the JSON-RPC stream on stdout.
#[rstest]
#[tokio::test]
async fn test_stdio_no_ansi_codes_in_output() -> TestResult {
    with_stdio(async |mut command| {
        let mut request = initialize_request();
        request.params = Some(serde_json::to_value(rmcp::model::ClientConfig::default())?);
        let mut frame = serde_json::to_vec(&request)?;
        frame.push(b'\n');
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let mut stdin = child.stdin.take().ok_or("Missing child stdin")?;
        let mut stdout = BufReader::new(child.stdout.take().ok_or("Missing child stdout")?);
        stdin.write_all(&frame).await?;
        let mut line = String::new();
        stdout.read_line(&mut line).await?;
        child.kill().await?;

        assert!(line.ends_with('\n'), "Missing complete initialize response");
        assert!(!line.contains('\x1b'), "ANSI escape on stdout");
        let response: JsonRpcResponse<InitializeResult> = serde_json::from_str(&line)?;
        assert_eq!(Some(response.id.into_json_value()), request.id);
        Ok(())
    })
    .await
}

/// Test that response is valid JSON (not corrupted by logs)
#[rstest]
#[tokio::test]
async fn test_stdio_response_is_valid_json() -> TestResult {
    run_stdio_test(async |client| {
        // Call list_tools to get a response
        let tools_result = client.list_tools(None).await?;

        // Verify it's a valid response (rmcp handles JSON parsing internally)
        assert!(
            !tools_result.tools.is_empty(),
            "Should have at least one tool"
        );

        Ok(())
    })
    .await?;
    Ok(())
}

// =============================================================================
// END-TO-END ROUNDTRIP TESTS
// =============================================================================

/// Test complete tools/list roundtrip via stdio
#[rstest]
#[tokio::test]
async fn test_stdio_roundtrip_tools_list() -> TestResult {
    run_stdio_test(async |client| {
        let tools = client.list_all_tools().await?;
        let expected_tools = [
            "search_code",
            "search_memory",
            "index_repo",
            "index_status",
            "clear_index",
            "store_memory",
            "get_memories",
            "list_memories",
            "memory_timeline",
            "inject_context",
            "start_session",
            "get_session",
            "list_sessions",
            "log_tool_call",
            "log_delegation",
            "validate_code",
            "analyze_code",
            "list_rules",
            "list_repos",
            "compare_branches",
            "analyze_impact",
            "project",
            "entity",
        ];
        for expected_tool in expected_tools {
            assert!(
                tools.iter().any(|tool| tool.name == expected_tool),
                "Missing {expected_tool} tool"
            );
        }
        let summary = tools
            .iter()
            .find(|tool| tool.name == "summarize_session")
            .ok_or("Missing summarize_session tool")?;
        assert_eq!(
            summary.description.as_deref(),
            Some("Retrieve a stored session summary by session ID.")
        );
        assert_eq!(
            summary.input_schema["properties"]["session_id"]["description"],
            "Session ID for the stored summary"
        );
        Ok(())
    })
    .await?;
    Ok(())
}

/// Test initialize request via stdio
#[rstest]
#[tokio::test]
async fn test_stdio_roundtrip_initialize() -> TestResult {
    run_stdio_test(async |client| {
        // Get peer info (already initialized by serve())
        let peer_info = client
            .peer_info()
            .ok_or("peer_info should be available after serve")?;

        // Verify protocol version is a proper string (not Debug format)
        let version_str = peer_info.protocol_version.to_string();
        assert!(
            !version_str.contains("ProtocolVersion"),
            "protocolVersion has Debug format leak"
        );

        // Verify serverInfo (rmcp 3.x: `server_info` is Option<Implementation>)
        let server_info = peer_info
            .server_info
            .as_ref()
            .ok_or("peer_info should carry server_info")?;
        assert!(!server_info.name.is_empty(), "Should have server name");

        Ok(())
    })
    .await?;
    Ok(())
}

/// Unknown tools must return the registry's typed parameter error.
#[rstest]
#[tokio::test]
async fn test_stdio_error_response_format() -> TestResult {
    run_stdio_test(async |client| {
        let error = call_tool(client, "nonexistent/method", serde_json::json!({}))
            .await
            .expect_err("unknown tool succeeded");
        let Some(ServiceError::McpError(response)) = error.downcast_ref::<ServiceError>() else {
            return Err(error);
        };
        assert_eq!(response.code, ErrorCode::INVALID_PARAMS);
        assert_eq!(response.message, "Unknown tool: nonexistent/method");
        Ok(())
    })
    .await?;
    Ok(())
}

/// Test that stderr never carries protocol messages. Test logging can be disabled.
#[rstest]
#[tokio::test]
async fn test_stdio_logs_go_to_stderr() -> TestResult {
    let logs = run_stdio_test(async |client| {
        assert!(!client.list_tools(None).await?.tools.is_empty());
        Ok(())
    })
    .await?;
    for line in logs.lines() {
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(line) {
            assert!(json.get("jsonrpc").is_none(), "JSON-RPC on stderr: {line}");
        }
    }
    Ok(())
}
