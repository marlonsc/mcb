//! Runtime defaults and execution flow configuration.
//!
//! Provides boot-time discovery of execution provenance defaults and
//! execution flow mode enumeration for MCP server dispatch.

use std::path::{Path, PathBuf};
use std::str::FromStr;

use uuid::Uuid;

use mcb_domain::ports::{RepositoryRegistryProvider, VcsProvider};
use mcb_utils::constants::ide::{
    IDE_CLAUDE_CODE, IDE_CURSOR, IDE_MCB_STDIO, IDE_OPENCODE, IDE_VSCODE,
};
use mcb_utils::constants::protocol::{
    EXECUTION_FLOW_HYBRID, EXECUTION_FLOW_SERVER_HYBRID, EXECUTION_FLOW_STDIO_ONLY,
};
use mcb_utils::utils::vcs_context::parse_org_and_project_from_remote_url;

/// Valid execution flow modes for MCP tool dispatch.
///
/// Determines how the MCP server processes requests: direct stdio,
/// client-bridged to a running HTTP daemon, or server-managed hybrid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionFlow {
    /// Direct stdio transport with no HTTP server.
    StdioOnly,
    /// Client bridges stdio calls to a running HTTP server.
    ClientHybrid,
    /// Server manages both HTTP and background stdio transport.
    ServerHybrid,
}

impl ExecutionFlow {
    /// Wire-format string for this execution flow.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::StdioOnly => EXECUTION_FLOW_STDIO_ONLY,
            Self::ClientHybrid => EXECUTION_FLOW_HYBRID,
            Self::ServerHybrid => EXECUTION_FLOW_SERVER_HYBRID,
        }
    }
}

impl std::fmt::Display for ExecutionFlow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ExecutionFlow {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            EXECUTION_FLOW_STDIO_ONLY => Ok(Self::StdioOnly),
            EXECUTION_FLOW_HYBRID => Ok(Self::ClientHybrid),
            EXECUTION_FLOW_SERVER_HYBRID => Ok(Self::ServerHybrid),
            other => Err(format!(
                "Invalid execution_flow '{other}'. Expected one of: {}, {}, {}",
                Self::StdioOnly.as_str(),
                Self::ClientHybrid.as_str(),
                Self::ServerHybrid.as_str(),
            )),
        }
    }
}

/// Boot-time execution provenance defaults used by context resolution.
#[derive(Debug, Clone)]
pub struct RuntimeDefaults {
    /// Workspace root discovered from the current working directory.
    pub workspace_root: Option<String>,
    /// Default repository path for tool execution.
    pub repo_path: Option<String>,
    /// Default repository identifier.
    pub repo_id: Option<String>,
    /// Default operator identifier.
    pub operator_id: Option<String>,
    /// Default machine identifier.
    pub machine_id: Option<String>,
    /// Default session identifier.
    pub session_id: Option<String>,
    /// Default agent program identifier.
    pub agent_program: Option<String>,
    /// Default model identifier.
    pub model_id: Option<String>,
    /// Default execution flow.
    pub execution_flow: Option<ExecutionFlow>,
    /// IDE/client session ID from the detected environment.
    pub client_session_id: Option<String>,
    /// Organization identifier auto-detected from git remote.
    pub org_id: Option<String>,
    /// Project identifier: the AI Hub registry project id of the workspace
    /// (ADR-060), else `owner/repo` of its git remote.
    pub project_id: Option<String>,
    /// Other ids the workspace's stored data may carry, in migration
    /// precedence order (ADR-060 D6); never `project_id`.
    pub legacy_project_ids: Vec<String>,
    /// Lowercased `owner/repo` path of the Git origin, the identity the
    /// project-key migration checks stored rows against.
    pub origin_path: Option<String>,
}

impl RuntimeDefaults {
    /// Discover runtime defaults once at server boot.
    pub async fn discover(
        vcs: &dyn VcsProvider,
        registry: &dyn RepositoryRegistryProvider,
        execution_flow: Option<ExecutionFlow>,
    ) -> Self {
        let cwd = std::env::current_dir().ok();
        Self::discover_from_path(vcs, registry, cwd.as_deref(), execution_flow).await
    }

    /// Discover runtime defaults from a given path.
    ///
    /// # Arguments
    /// * `vcs` - VCS provider for repository discovery
    /// * `registry` - Host repository registry (ADR-060)
    /// * `cwd` - Current working directory (optional)
    /// * `execution_flow` - Execution flow mode (optional)
    ///
    /// # Returns
    /// `RuntimeDefaults` with discovered values
    pub async fn discover_from_path(
        vcs: &dyn VcsProvider,
        registry: &dyn RepositoryRegistryProvider,
        cwd: Option<&Path>,
        execution_flow: Option<ExecutionFlow>,
    ) -> Self {
        let resolved_cwd = cwd.and_then(|p| std::fs::canonicalize(p).ok());
        let workspace_root = match resolved_cwd.as_deref() {
            Some(path) => discover_workspace_root(vcs, path).await,
            None => None,
        };

        let repo_path = workspace_root.clone();
        let repo_id = if let Some(path) = workspace_root.as_deref() {
            vcs.open_repository(Path::new(path))
                .await
                .ok()
                .map(|repo| vcs.repository_id(&repo).into_string())
        } else {
            None
        };

        let machine_id = hostname::get()
            .ok()
            .and_then(|h| h.into_string().ok())
            .or_else(|| std::env::var("HOSTNAME").ok());

        let (agent_program, client_session_id) = detect_ide();

        let origin = workspace_root.as_deref().and_then(git_origin_url);
        let identity = origin
            .as_deref()
            .and_then(parse_org_and_project_from_remote_url);
        if workspace_root.is_some() && identity.is_none() {
            mcb_domain::warn!(
                "RuntimeDefaults",
                "the workspace has no parseable Git origin; no project id is discovered (ADR-060)"
            );
        }
        let registered_project_id = match (workspace_root.as_deref(), origin.as_deref()) {
            (Some(root), Some(origin)) if identity.is_some() => {
                registered_project_id(registry, Path::new(root), origin).await
            }
            _ => None,
        };
        // Why owner/repo: the fallback must be the same key form the registry
        // writes, so data never splits between hosts with and without AI Hub.
        let remote_project_id = identity
            .as_ref()
            .map(|(owner, repo)| format!("{owner}/{repo}"));
        let auto_project_id = registered_project_id.or(remote_project_id);
        let legacy_project_ids = identity
            .as_ref()
            .map(|(owner, repo)| legacy_project_ids(owner, repo, auto_project_id.as_deref()))
            .unwrap_or_default();
        let origin_path = identity
            .as_ref()
            .map(|(owner, repo)| format!("{owner}/{repo}").to_ascii_lowercase());
        let org_id = identity.map(|(owner, _)| owner);

        Self {
            workspace_root,
            repo_path,
            repo_id,
            operator_id: std::env::var("USER").ok(),
            machine_id,
            session_id: Some(Uuid::new_v4().to_string()),
            agent_program: Some(agent_program),
            client_session_id,
            // No fabricated default: an absent model id stays absent so the
            // missing-field validation sees it (docs/MCP_TOOLS.md: no UNKNOWN
            // placeholders).
            model_id: None,
            execution_flow,
            org_id,
            project_id: auto_project_id,
            legacy_project_ids,
            origin_path,
        }
    }
}

/// Ids this checkout's data may carry, in migration precedence order: the
/// repository path stored before ADR-060 by the SCP parser, the first segment
/// after the owner that the former HTTPS parser stored for nested groups, and
/// the `owner/repo` form. `project_id` itself is never a candidate.
fn legacy_project_ids(owner: &str, repo: &str, project_id: Option<&str>) -> Vec<String> {
    let mut candidates = vec![repo.to_owned()];
    if let Some((first, _)) = repo.split_once('/') {
        candidates.push(first.to_owned());
    }
    candidates.push(format!("{owner}/{repo}"));
    let mut unique = Vec::new();
    for candidate in candidates {
        if Some(candidate.as_str()) != project_id && !unique.contains(&candidate) {
            unique.push(candidate);
        }
    }
    unique
}

/// Discover the workspace root by walking up the directory tree.
async fn discover_workspace_root(vcs: &dyn VcsProvider, cwd: &Path) -> Option<String> {
    let mut discovered_root: Option<PathBuf> = None;

    for candidate in cwd.ancestors() {
        if vcs.open_repository(candidate).await.is_ok() {
            discovered_root = Some(candidate.to_path_buf());
            continue;
        }

        if discovered_root.is_some() {
            break;
        }
    }

    discovered_root.map(|path| path.to_string_lossy().into_owned())
}

/// Detect the IDE/client from environment variables.
///
/// Returns `(agent_program, client_session_id)` where `agent_program` is the
/// detected IDE name and `client_session_id` is the IDE-specific session identifier.
///
/// Detection cascade (first match wins):
/// 1. `CURSOR_TRACE_ID` → Cursor
/// 2. `CLAUDE_CODE` or `CLAUDE_SESSION_ID` → Claude Code
/// 3. `OPENCODE_SESSION_ID` → `OpenCode`
/// 4. `VSCODE_PID` or `TERM_PROGRAM=vscode` → VS Code
/// 5. Fallback → "mcb-stdio"
fn detect_ide() -> (String, Option<String>) {
    // Cursor: sets CURSOR_TRACE_ID
    if let Ok(trace_id) = std::env::var("CURSOR_TRACE_ID") {
        return (IDE_CURSOR.to_owned(), Some(trace_id));
    }

    // Claude Code: sets CLAUDE_CODE=1 or CLAUDE_SESSION_ID
    if std::env::var("CLAUDE_CODE").is_ok() {
        let session_id = std::env::var("CLAUDE_SESSION_ID").ok();
        return (IDE_CLAUDE_CODE.to_owned(), session_id);
    }
    if let Ok(session_id) = std::env::var("CLAUDE_SESSION_ID") {
        return (IDE_CLAUDE_CODE.to_owned(), Some(session_id));
    }

    // OpenCode: sets OPENCODE_SESSION_ID
    if let Ok(session_id) = std::env::var("OPENCODE_SESSION_ID") {
        return (IDE_OPENCODE.to_owned(), Some(session_id));
    }

    // VS Code: sets VSCODE_PID or TERM_PROGRAM=vscode
    if std::env::var("VSCODE_PID").is_ok()
        || std::env::var("TERM_PROGRAM").is_ok_and(|v| v.eq_ignore_ascii_case(IDE_VSCODE))
    {
        return (IDE_VSCODE.to_owned(), std::env::var("VSCODE_PID").ok());
    }

    // Fallback: plain stdio
    (IDE_MCB_STDIO.to_owned(), None)
}

/// Project id the AI Hub registry holds for the workspace (ADR-060).
///
/// Reads the registry through AI Hub and, when no entry names the
/// workspace's origin, asks AI Hub to register the checkout. Without AI Hub
/// on the host, or when AI Hub refuses, the caller keeps the git-remote
/// discovery and the reason is logged.
async fn registered_project_id(
    registry: &dyn RepositoryRegistryProvider,
    workspace_root: &Path,
    origin: &str,
) -> Option<String> {
    if !registry.is_available() {
        mcb_domain::warn!(
            "RuntimeDefaults",
            "AI Hub is not installed under its managed roots; the project id comes from the git remote (ADR-060)"
        );
        return None;
    }
    let lookup = async {
        let shown = registry.show(None).await?;
        if let Some(project_id) = shown.project_for_remote(origin) {
            return Ok(Some(project_id.to_owned()));
        }
        let registered = registry.register(workspace_root).await?;
        Ok::<_, mcb_domain::error::Error>(registered.project_for_remote(origin).map(str::to_owned))
    };
    match lookup.await {
        Ok(project_id) => project_id,
        Err(error) => {
            mcb_domain::warn!(
                "RuntimeDefaults",
                "AI Hub repository registry failed or timed out; the project id comes from the git remote (ADR-060)",
                &error
            );
            None
        }
    }
}

/// `git remote get-url origin` of the given directory.
fn git_origin_url(workspace_root: &str) -> Option<String> {
    let output = std::process::Command::new("git")
        .args(["remote", "get-url", "origin"])
        .current_dir(workspace_root)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    // Why the filter: Git prints the remote name itself when `origin` has no
    // URL, and that placeholder is not a remote.
    Some(String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .filter(|origin| !origin.is_empty() && origin != "origin")
}
