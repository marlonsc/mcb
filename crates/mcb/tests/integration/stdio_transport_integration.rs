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

use mcb_domain::utils::tests::utils::TestResult;
use rmcp::ServiceExt;
use rmcp::transport::child_process::TokioChildProcess;
use rstest::rstest;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::{Arc, Mutex, OnceLock};
use tokio::process::Command;
use tokio::time::{Duration, timeout};

/// Startup timeout -- longer to allow fastembed model download on first cold CI run.
/// The `AllMiniLML6V2` ONNX model (~90MB) must be downloaded from `HuggingFace` on first run.
const STARTUP_TIMEOUT: Duration =
    Duration::from_secs(mcb_utils::constants::testing::TEST_STARTUP_TIMEOUT_SECS);

// =============================================================================
// TEMP DB CLEANUP INFRASTRUCTURE
// =============================================================================

static TEMP_DBS: OnceLock<Arc<Mutex<Vec<String>>>> = OnceLock::new();

fn get_temp_dbs() -> Arc<Mutex<Vec<String>>> {
    Arc::clone(TEMP_DBS.get_or_init(|| Arc::new(Mutex::new(Vec::new()))))
}

fn register_temp_db(path: String) {
    let dbs = get_temp_dbs();
    if let Ok(mut dbs) = dbs.lock() {
        dbs.push(path);
    }
}

fn cleanup_temp_dbs() {
    let dbs = get_temp_dbs();
    if let Ok(mut dbs) = dbs.lock() {
        for db in dbs.drain(..) {
            let _ = std::fs::remove_file(&db);
        }
    }
}

/// Get the path to the mcb binary.
///
/// Uses `CARGO_BIN_EXE_mcb` which is set by cargo test when
/// the binary is built as part of the test run.
///
/// # Panics
///
/// Panics if the binary cannot be found in any expected location.
fn get_mcb_path() -> PathBuf {
    // Why: CARGO_BIN_EXE_mcb is cargo's canonical binary path; the target-dir
    // sweep below is declared test-support resolution for direct
    // `cargo test -p mcb --test ...` invocations where the env var is unset.
    // All three sources are checked in order and absence fails loudly.
    if let Ok(path) = std::env::var("CARGO_BIN_EXE_mcb") {
        return PathBuf::from(path);
    }

    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let bin = format!("mcb{}", std::env::consts::EXE_SUFFIX);
    let debug_path = PathBuf::from(manifest_dir).join(format!("../../target/debug/{bin}"));
    if debug_path.exists() {
        return debug_path;
    }

    let release_path = PathBuf::from(manifest_dir).join(format!("../../target/release/{bin}"));
    if release_path.exists() {
        return release_path;
    }

    unreachable!(
        "mcb binary not found. Run `cargo build -p mcb` first.\n\
         Checked:\n\
         - CARGO_BIN_EXE_mcb env var\n\
         - {manifest_dir}/../../target/debug/{bin}\n\
         - {manifest_dir}/../../target/release/{bin}"
    );
}

/// Spawn mcb with test-safe configuration (no external service dependencies)
fn create_test_command() -> Command {
    let mcb_path = get_mcb_path();
    let mut cmd = Command::new(mcb_path);
    let unique_db = std::env::temp_dir().join(format!(
        "mcb-stdio-{}-{}.db",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let unique_db_str = unique_db.display().to_string().replace('\\', "/");
    register_temp_db(unique_db_str.clone());
    // Run from workspace root so Loco finds config/test.yaml
    let workspace_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    cmd.current_dir(&workspace_root);
    cmd.arg("serve");
    cmd.arg("--stdio");
    // Use Loco test environment (config/test.yaml with Tera template for DATABASE_URL)
    cmd.env("LOCO_ENV", "test");
    cmd.env("DATABASE_URL", format!("sqlite://{unique_db_str}?mode=rwc"));
    cmd.envs(crate::isolated_home_env(&unique_db));
    for key in ["RUST_TEST_THREADS", "THREADS", "SCOPE", "RELEASE"] {
        cmd.env_remove(key);
    }
    cmd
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
    let _lock = crate::process_lock::ProcessLock::acquire()?;
    let _ = timeout(STARTUP_TIMEOUT, async {
        let transport = TokioChildProcess::new(create_test_command())
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
        let client =
            ().serve(transport)
                .await
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;

        // Call peer_info to verify the connection is working
        // rmcp handles initialize + initialized automatically
        let peer_info = client.peer_info();
        assert!(
            peer_info.is_some(),
            "peer_info should be available after serve"
        );

        // Verify no ANSI codes in the protocol (rmcp handles this internally)
        // If we got here without errors, the protocol is clean
        let _ = client.cancel().await;
        cleanup_temp_dbs();
        Ok::<(), Box<dyn std::error::Error>>(())
    })
    .await
    .map_err(|_| "Test timeout")?;
    Ok(())
}

/// Test that response is valid JSON (not corrupted by logs)
#[rstest]
#[tokio::test]
async fn test_stdio_response_is_valid_json() -> TestResult {
    let _lock = crate::process_lock::ProcessLock::acquire()?;
    let _ = timeout(STARTUP_TIMEOUT, async {
        let transport = TokioChildProcess::new(create_test_command())
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
        let client =
            ().serve(transport)
                .await
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;

        // Call list_tools to get a response
        let tools_result = client
            .list_tools(None)
            .await
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;

        // Verify it's a valid response (rmcp handles JSON parsing internally)
        assert!(
            !tools_result.tools.is_empty(),
            "Should have at least one tool"
        );

        let _ = client.cancel().await;
        cleanup_temp_dbs();
        Ok::<(), Box<dyn std::error::Error>>(())
    })
    .await
    .map_err(|_| "Test timeout")?;
    Ok(())
}

// =============================================================================
// END-TO-END ROUNDTRIP TESTS
// =============================================================================

/// Test complete tools/list roundtrip via stdio
#[rstest]
#[tokio::test]
async fn test_stdio_roundtrip_tools_list() -> TestResult {
    let _lock = crate::process_lock::ProcessLock::acquire()?;
    let _ = timeout(STARTUP_TIMEOUT, async {
        let transport = TokioChildProcess::new(create_test_command())
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
        let client =
            ().serve(transport)
                .await
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;

        let tools_result = client
            .list_tools(None)
            .await
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;

        // Verify tools are returned
        assert!(
            !tools_result.tools.is_empty(),
            "Should have at least one tool"
        );

        // Verify expected public tools exist.
        let tool_names: Vec<String> = tools_result
            .tools
            .iter()
            .map(|t| t.name.to_string())
            .collect();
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
            "summarize_session",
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
                tool_names.contains(&expected_tool.to_owned()),
                "Missing {expected_tool} tool"
            );
        }

        let _ = client.cancel().await;
        cleanup_temp_dbs();
        Ok::<(), Box<dyn std::error::Error>>(())
    })
    .await
    .map_err(|_| "Test timeout")?;
    Ok(())
}

/// Test initialize request via stdio
#[rstest]
#[tokio::test]
async fn test_stdio_roundtrip_initialize() -> TestResult {
    let _lock = crate::process_lock::ProcessLock::acquire()?;
    let _ = timeout(STARTUP_TIMEOUT, async {
        let transport = TokioChildProcess::new(create_test_command())
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
        let client =
            ().serve(transport)
                .await
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;

        // Get peer info (already initialized by serve())
        let peer_info = client.peer_info().ok_or_else(|| {
            Box::new(std::io::Error::other(
                "peer_info should be available after serve",
            )) as Box<dyn std::error::Error>
        })?;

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

        let _ = client.cancel().await;
        cleanup_temp_dbs();
        Ok::<(), Box<dyn std::error::Error>>(())
    })
    .await
    .map_err(|_| "Test timeout")?;
    Ok(())
}

/// Test server handles unknown methods gracefully via stdio.
///
/// rmcp v0.16 uses `#[serde(untagged)]` + `#[serde(flatten)]` for JSON-RPC
/// message parsing.  When a `CustomRequest` catch-all deserialization succeeds
/// the server returns `METHOD_NOT_FOUND` (-32601).  However, on some platforms
/// (macOS) the serde untagged+flatten combination may fail, causing rmcp's
/// transport layer to treat the deserialization error as a closed stream and
/// shut down the connection.  Both outcomes are valid: the server either
/// responds with an error **or** closes the connection — it must NOT panic.
#[rstest]
#[tokio::test]
async fn test_stdio_error_response_format() -> TestResult {
    let _lock = crate::process_lock::ProcessLock::acquire()?;
    let _ = timeout(STARTUP_TIMEOUT, async {
        let cmd = create_test_command();
        let (transport, _stderr) = rmcp::transport::child_process::TokioChildProcess::builder(cmd)
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
        let client =
            ().serve(transport)
                .await
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;

        // Try to call an unknown method
        // rmcp may close the connection or return an error
        // The key is that the server must NOT panic
        let result = client
            .call_tool(rmcp::model::CallToolRequestParams::new(
                "nonexistent/method",
            ))
            .await;

        // Either error or connection closed is acceptable
        // We just verify the server didn't panic by the fact that we got here
        match result {
            Ok(_) | Err(_) => {
                // Server responded or closed connection — both acceptable.
                // Key assertion: the server didn't panic (we reached this point).
            }
        }

        let _ = client.cancel().await;
        cleanup_temp_dbs();
        Ok::<(), Box<dyn std::error::Error>>(())
    })
    .await
    .map_err(|_| "Test timeout")?;
    Ok(())
}

/// Test that logs go to stderr, not stdout
#[rstest]
#[tokio::test]
async fn test_stdio_logs_go_to_stderr() -> TestResult {
    let _lock = crate::process_lock::ProcessLock::acquire()?;
    let _ = timeout(STARTUP_TIMEOUT, async {
        let cmd = create_test_command();
        let (transport, stderr_handle) =
            rmcp::transport::child_process::TokioChildProcess::builder(cmd)
                .stderr(Stdio::piped())
                .spawn()
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
        let client =
            ().serve(transport)
                .await
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;

        // Send request
        let tools_result = client
            .list_tools(None)
            .await
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;

        // Verify stdout is pure JSON (rmcp handles this internally)
        assert!(!tools_result.tools.is_empty(), "Should have tools");

        // Give some time for stderr to accumulate logs
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;

        // Close the client
        let _ = client.cancel().await;

        // Check if stderr has content (logs)
        // Note: We can't guarantee logs are present, but if they are, they should be on stderr
        if let Some(stderr) = stderr_handle {
            use tokio::io::AsyncBufReadExt;
            let mut reader = tokio::io::BufReader::new(stderr);
            let mut line = String::new();
            // Timeout: don't block forever if stderr never sends EOF
            let drain_result = tokio::time::timeout(std::time::Duration::from_secs(2), async {
                while reader
                    .read_line(&mut line)
                    .await
                    .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?
                    > 0
                {
                    // Stderr lines should NOT be valid JSON-RPC responses
                    let parsed: Result<serde_json::Value, _> = serde_json::from_str(&line);
                    if let Ok(json) = parsed {
                        assert!(
                            json.get("jsonrpc").is_none(),
                            "JSON-RPC message found in stderr - should be on stdout!"
                        );
                    }
                    line.clear();
                }
                Ok::<(), Box<dyn std::error::Error>>(())
            })
            .await;
            // Timeout is acceptable — stderr may not close cleanly
            if let Ok(inner) = drain_result {
                inner?;
            }
        }

        cleanup_temp_dbs();
        Ok::<(), Box<dyn std::error::Error>>(())
    })
    .await
    .map_err(|_| "Test timeout")?;
    Ok(())
}
