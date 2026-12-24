use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use mcb_domain::registry::hybrid_search::{
    HybridSearchProviderConfig, resolve_hybrid_search_provider,
};
use mcb_domain::registry::vcs::{VcsProviderConfig, resolve_vcs_provider};
use mcb_server::args::{SearchArgs, SearchResource};
use mcb_server::handlers::SearchHandler;
use mcb_server::tools::RuntimeDefaults;
use mcb_utils::constants::ide::{
    IDE_CLAUDE_CODE, IDE_CURSOR, IDE_MCB_STDIO, IDE_OPENCODE, IDE_VSCODE,
};
use rmcp::handler::server::wrapper::Parameters;
use rstest::rstest;
use serial_test::serial;

use crate::utils::test_fixtures::create_test_mcb_state;
use mcb_domain::utils::tests::mcp_assertions::error_text;
use mcb_domain::utils::tests::utils::TestResult;

/// Resolve VCS provider via domain registry
fn resolve_default_vcs() -> Option<Arc<dyn mcb_domain::ports::VcsProvider>> {
    resolve_vcs_provider(&VcsProviderConfig::new(
        mcb_utils::constants::DEFAULT_VCS_PROVIDER,
    ))
    .ok()
}

/// AI Hub registry adapter confined to an empty home, as on a host where AI
/// Hub is not installed (ADR-060).
fn absent_registry()
-> mcb_domain::error::Result<Arc<dyn mcb_domain::ports::RepositoryRegistryProvider>> {
    crate::utils::test_fixtures::isolated_repository_registry()
}

/// Resolve hybrid search via domain registry
fn resolve_default_hybrid_search() -> Option<Arc<dyn mcb_domain::ports::HybridSearchProvider>> {
    resolve_hybrid_search_provider(&HybridSearchProviderConfig::new(
        mcb_utils::constants::DEFAULT_HYBRID_SEARCH_PROVIDER,
    ))
    .ok()
}

/// Resolve repo root from `CARGO_MANIFEST_DIR` (works in CI and local dev)
fn mcb_repo_root() -> &'static str {
    // CARGO_MANIFEST_DIR points to crates/mcb-server; go up two levels to repo root
    static ROOT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    ROOT.get_or_init(|| {
        let manifest = std::env::var("CARGO_MANIFEST_DIR")
            .unwrap_or_else(|_| "/home/marlonsc/mcb/crates/mcb-server".to_owned());
        Path::new(&manifest)
            .parent() // crates/
            .and_then(|p| p.parent()) // repo root
            .map_or_else(|| manifest.clone(), |p| p.to_string_lossy().into_owned())
    })
}

fn probe_agent_program(
    env_overrides: &[(&str, &str)],
    env_removals: &[&str],
) -> Option<(std::process::ExitStatus, String, String)> {
    let exe = std::env::current_exe().ok()?;
    let mut command = Command::new(exe);
    command
        .arg("--exact")
        .arg("auto_context_tests_integration::test_ide_probe_runtime_defaults")
        .arg("--nocapture")
        .env("MCB_IDE_PROBE", "1");

    for key in env_removals {
        command.env_remove(key);
    }
    for (key, value) in env_overrides {
        command.env(key, value);
    }

    let output = command.output().ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    Some((output.status, stdout, stderr))
}

fn parse_agent_program(output: &str) -> Option<String> {
    // With --nocapture the test harness may embed the println on the same
    // line as the test name, e.g.:
    //   "test auto_context_tests::test_ide_probe_runtime_defaults ... AGENT_PROGRAM=cursor"
    // So we search for the marker anywhere in each line, not just at the start.
    const MARKER: &str = "AGENT_PROGRAM=";
    output.lines().find_map(|line| {
        line.find(MARKER)
            .map(|pos| line[pos + MARKER.len()..].trim().to_owned())
    })
}

fn detect_agent_program_from_env() -> String {
    if std::env::var("CURSOR_TRACE_ID").is_ok() {
        return IDE_CURSOR.to_owned();
    }
    if std::env::var("CLAUDE_CODE").is_ok() || std::env::var("CLAUDE_SESSION_ID").is_ok() {
        return IDE_CLAUDE_CODE.to_owned();
    }
    if std::env::var("OPENCODE_SESSION_ID").is_ok() {
        return IDE_OPENCODE.to_owned();
    }
    if std::env::var("VSCODE_PID").is_ok()
        || std::env::var("TERM_PROGRAM").is_ok_and(|v| v.eq_ignore_ascii_case(IDE_VSCODE))
    {
        return IDE_VSCODE.to_owned();
    }
    IDE_MCB_STDIO.to_owned()
}

#[rstest]
#[tokio::test]
async fn test_ide_probe_runtime_defaults() -> TestResult {
    let probe_enabled = std::env::var("MCB_IDE_PROBE").ok().as_deref() == Some("1");
    if !probe_enabled {
        assert!(!probe_enabled, "probe is disabled unless MCB_IDE_PROBE=1");
        return Ok(());
    }

    let Some(provider) = resolve_default_vcs() else {
        let detected = detect_agent_program_from_env();
        println!("AGENT_PROGRAM={detected}");
        assert!(
            !detected.is_empty(),
            "fallback agent program detection should return a value"
        );
        return Ok(());
    };
    let defaults = RuntimeDefaults::discover_from_path(
        &*provider,
        &*absent_registry()?,
        Some(Path::new(mcb_repo_root())),
        None,
    )
    .await;

    let agent_program = defaults.agent_program.unwrap_or_default();
    println!("AGENT_PROGRAM={agent_program}");
    assert!(
        !agent_program.is_empty(),
        "runtime default discovery should return an agent program"
    );
    Ok(())
}

#[rstest]
#[tokio::test]
#[serial]
async fn test_ide_detection_from_env_vars() {
    let ide_env_keys = [
        "CURSOR_TRACE_ID",
        "VSCODE_PID",
        "CLAUDE_CODE",
        "CLAUDE_SESSION_ID",
        "OPENCODE_SESSION_ID",
        "TERM_PROGRAM",
    ];

    let cursor_probe = probe_agent_program(&[("CURSOR_TRACE_ID", "test123")], &ide_env_keys);
    let Some((cursor_status, cursor_stdout, cursor_stderr)) = cursor_probe else {
        panic!("cursor probe process failed to start");
    };
    assert!(
        cursor_status.success(),
        "cursor probe failed: stdout={cursor_stdout} stderr={cursor_stderr}"
    );
    assert_eq!(
        parse_agent_program(&format!("{cursor_stdout}\n{cursor_stderr}")).as_deref(),
        Some(IDE_CURSOR),
        "cursor stdout was: {cursor_stdout}, stderr was: {cursor_stderr}"
    );

    let vscode_probe = probe_agent_program(&[("VSCODE_PID", "12345")], &ide_env_keys);
    let Some((vscode_status, vscode_stdout, vscode_stderr)) = vscode_probe else {
        panic!("vscode probe process failed to start");
    };
    assert!(
        vscode_status.success(),
        "vscode probe failed: stdout={vscode_stdout} stderr={vscode_stderr}"
    );
    assert_eq!(
        parse_agent_program(&format!("{vscode_stdout}\n{vscode_stderr}")).as_deref(),
        Some(IDE_VSCODE),
        "vscode stdout was: {vscode_stdout}, stderr was: {vscode_stderr}"
    );

    let claude_probe = probe_agent_program(&[("CLAUDE_CODE", "1")], &ide_env_keys);
    let Some((claude_status, claude_stdout, claude_stderr)) = claude_probe else {
        panic!("claude probe process failed to start");
    };
    assert!(
        claude_status.success(),
        "claude probe failed: stdout={claude_stdout} stderr={claude_stderr}"
    );
    assert_eq!(
        parse_agent_program(&format!("{claude_stdout}\n{claude_stderr}")).as_deref(),
        Some(IDE_CLAUDE_CODE),
        "claude stdout was: {claude_stdout}, stderr was: {claude_stderr}"
    );

    let fallback_probe = probe_agent_program(&[], &ide_env_keys);
    let Some((fallback_status, fallback_stdout, fallback_stderr)) = fallback_probe else {
        panic!("fallback probe process failed to start");
    };
    assert!(
        fallback_status.success(),
        "fallback probe failed: stdout={fallback_stdout} stderr={fallback_stderr}"
    );
    assert_eq!(
        parse_agent_program(&format!("{fallback_stdout}\n{fallback_stderr}")).as_deref(),
        Some(IDE_MCB_STDIO),
        "fallback stdout was: {fallback_stdout}, stderr was: {fallback_stderr}"
    );
}

#[rstest]
#[tokio::test]
async fn test_search_without_collection_auto_resolves() {
    let Some((state, _services_temp_dir)) = create_test_mcb_state().await else {
        return;
    };
    let Some(hybrid_search) = resolve_default_hybrid_search() else {
        return;
    };
    let handler = SearchHandler::new(
        state.mcp_server.search_service(),
        state.mcp_server.memory_service(),
        hybrid_search,
        state.mcp_server.indexing_service(),
    );

    let args = SearchArgs {
        query: "test query".to_owned(),
        org_id: None,
        resource: SearchResource::Code,
        collection: None,
        limit: Some(10),
        min_score: None,
        tags: None,
        session_id: None,
        extensions: None,
        filters: None,
        token: None,
        repo_id: Some("test-repo".to_owned()),
        repo_path: None,
    };

    let result = handler.handle(Parameters(args)).await;
    let response = result.expect("search handler should return response");
    let message = error_text(&response);

    assert!(!message.contains("collection could not be resolved"));
}

#[rstest]
#[tokio::test]
async fn test_search_with_explicit_collection_still_works() {
    let Some((state, _services_temp_dir)) = create_test_mcb_state().await else {
        return;
    };
    let Some(hybrid_search) = resolve_default_hybrid_search() else {
        return;
    };
    let handler = SearchHandler::new(
        state.mcp_server.search_service(),
        state.mcp_server.memory_service(),
        hybrid_search,
        state.mcp_server.indexing_service(),
    );

    let args = SearchArgs {
        query: "test query".to_owned(),
        org_id: None,
        resource: SearchResource::Code,
        collection: Some("invalid/collection".to_owned()),
        limit: Some(10),
        min_score: None,
        tags: None,
        session_id: None,
        extensions: None,
        filters: None,
        token: None,
        repo_id: Some("test-repo".to_owned()),
        repo_path: None,
    };

    let result = handler.handle(Parameters(args)).await;
    let response = result.expect("search handler should return response");
    let message = error_text(&response);

    assert!(response.is_error.unwrap_or(false));
    assert!(message.contains("collection name contains invalid characters"));
}

#[rstest]
#[tokio::test]
async fn test_context_fields_populated_in_defaults() -> TestResult {
    let Some(provider) = resolve_default_vcs() else {
        return Ok(());
    };
    let defaults = RuntimeDefaults::discover_from_path(
        &*provider,
        &*absent_registry()?,
        Some(Path::new(mcb_repo_root())),
        None,
    )
    .await;

    assert!(defaults.session_id.is_some());
    assert!(defaults.repo_id.is_some());
    assert!(defaults.workspace_root.is_some());
    assert!(defaults.operator_id.is_some());
    Ok(())
}

#[rstest]
#[tokio::test]
async fn test_org_id_from_git_remote() -> TestResult {
    let Some(provider) = resolve_default_vcs() else {
        return Ok(());
    };
    let defaults = RuntimeDefaults::discover_from_path(
        &*provider,
        &*absent_registry()?,
        Some(Path::new(mcb_repo_root())),
        None,
    )
    .await;

    assert!(defaults.org_id.is_some());
    Ok(())
}

/// Without AI Hub on the host the project id still comes from the git remote
/// (ADR-060: the registry is consulted only through AI Hub, never its file).
#[rstest]
#[tokio::test]
async fn test_project_id_from_git_remote_without_ai_hub() -> TestResult {
    let Some(provider) = resolve_default_vcs() else {
        return Ok(());
    };
    let origin = Command::new("git")
        .args(["remote", "get-url", "origin"])
        .current_dir(mcb_repo_root())
        .output()
        .expect("git remote get-url origin");
    let expected = mcb_utils::utils::vcs_context::parse_org_and_project_from_remote_url(
        String::from_utf8_lossy(&origin.stdout).trim(),
    )
    .expect("the mcb checkout has a parseable origin");

    let defaults = RuntimeDefaults::discover_from_path(
        &*provider,
        &*absent_registry()?,
        Some(Path::new(mcb_repo_root())),
        None,
    )
    .await;

    // The fallback key has the registry's `owner/repo` form, and both the
    // pre-ADR-060 repository name and that form are offered for migration
    // only when they differ from it.
    let (owner, repo) = expected;
    assert_eq!(defaults.project_id, Some(format!("{owner}/{repo}")));
    assert_eq!(defaults.legacy_project_ids, vec![repo]);
    Ok(())
}

/// Legacy project ids are offered in precedence order (ADR-060 D6): the
/// repository path the SCP parser stored, the first segment after the owner
/// that the former HTTPS parser stored for nested groups, then `owner/repo`
/// when it is not the resolved id. Discovered on a real Git checkout.
#[rstest]
#[case("git@github.com:owner/repo.git", "owner/repo", &["repo"])]
#[case("https://gitlab.com/group/sub/repo.git", "group/sub/repo", &["sub/repo", "sub"])]
#[case("git@gitlab.com:group/sub/repo.git", "group/sub/repo", &["sub/repo", "sub"])]
#[tokio::test]
async fn test_legacy_project_ids_follow_precedence(
    #[case] origin: &str,
    #[case] project_id: &str,
    #[case] legacy: &[&str],
) -> TestResult {
    let provider = resolve_vcs_provider(&VcsProviderConfig::new(
        mcb_utils::constants::DEFAULT_VCS_PROVIDER,
    ))?;
    let checkout = tempfile::tempdir()?;
    // Why the commit: the Git provider opens only a repository with a HEAD.
    for args in [
        vec!["init", "--quiet"],
        vec![
            "-c",
            "user.name=mcb",
            "-c",
            "user.email=mcb@example.invalid",
            "commit",
            "--allow-empty",
            "--quiet",
            "-m",
            "init",
        ],
        vec!["remote", "add", "origin", origin],
    ] {
        let status = Command::new("git")
            .args(&args)
            .current_dir(checkout.path())
            .status()?;
        assert!(status.success(), "git {args:?}");
    }

    let defaults = RuntimeDefaults::discover_from_path(
        &*provider,
        &*absent_registry()?,
        Some(checkout.path()),
        None,
    )
    .await;

    assert_eq!(defaults.project_id.as_deref(), Some(project_id));
    let expected: Vec<String> = legacy.iter().map(|id| (*id).to_owned()).collect();
    assert_eq!(defaults.legacy_project_ids, expected);
    Ok(())
}

/// When the registry key is not `owner/repo` (an alias such as `repo-alias`),
/// `owner/repo` itself becomes the last legacy candidate (ADR-060 D6). The
/// managed `ai-hub` here is a contract fixture under a temporary home that
/// prints AI Hub's documented `RepositoriesShowReport` JSON.
#[cfg(unix)]
#[rstest]
#[tokio::test]
async fn test_owner_repo_is_the_last_legacy_id_under_a_registry_alias() -> TestResult {
    use std::os::unix::fs::PermissionsExt;

    use mcb_domain::registry::repository_registry::{
        RepositoryRegistryProviderConfig, resolve_repository_registry_provider,
    };

    let provider = resolve_vcs_provider(&VcsProviderConfig::new(
        mcb_utils::constants::DEFAULT_VCS_PROVIDER,
    ))?;
    let checkout = tempfile::tempdir()?;
    for args in [
        vec!["init", "--quiet"],
        vec![
            "-c",
            "user.name=mcb",
            "-c",
            "user.email=mcb@example.invalid",
            "commit",
            "--allow-empty",
            "--quiet",
            "-m",
            "init",
        ],
        vec![
            "remote",
            "add",
            "origin",
            "git@gitlab.com:group/sub/repo.git",
        ],
    ] {
        let status = Command::new("git")
            .args(&args)
            .current_dir(checkout.path())
            .status()?;
        assert!(status.success(), "git {args:?}");
    }
    let home = tempfile::tempdir()?;
    let bin = home.path().join(".local/bin");
    std::fs::create_dir_all(&bin)?;
    let ai_hub = bin.join("ai-hub");
    std::fs::write(
        &ai_hub,
        "#!/bin/sh\nprintf '%s' '{\"registry_file\":\"repositories.yaml\",\"projects\":{\"repo-alias\":{\"canonical_remote\":\"https://gitlab.com/group/sub/repo.git\"}}}'\n",
    )?;
    std::fs::set_permissions(&ai_hub, std::fs::Permissions::from_mode(0o755))?;
    let registry = resolve_repository_registry_provider(
        &RepositoryRegistryProviderConfig::new(
            mcb_utils::constants::DEFAULT_REPOSITORY_REGISTRY_PROVIDER,
        )
        .with_home(home.path().to_string_lossy()),
    )?;

    let defaults =
        RuntimeDefaults::discover_from_path(&*provider, &*registry, Some(checkout.path()), None)
            .await;

    assert_eq!(defaults.project_id.as_deref(), Some("repo-alias"));
    assert_eq!(
        defaults.legacy_project_ids,
        vec![
            "sub/repo".to_owned(),
            "sub".to_owned(),
            "group/sub/repo".to_owned()
        ]
    );
    Ok(())
}
