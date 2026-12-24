//!
//! **Documentation**: [docs/modules/domain.md](../../../../docs/modules/domain.md)
//!
/// VCS context (branch, commit, repo id) captured from the current environment.
#[derive(Clone)]
pub struct VcsContext {
    /// Stores the branch value.
    pub branch: Option<String>,
    /// Stores the commit value.
    pub commit: Option<String>,
    /// Stores the repo id value.
    pub repo_id: Option<String>,
}

impl VcsContext {
    /// Creates a new `VcsContext` from pre-resolved values.
    #[must_use]
    pub fn new(branch: Option<String>, commit: Option<String>, repo_id: Option<String>) -> Self {
        Self {
            branch,
            commit,
            repo_id,
        }
    }
}

// ---------------------------------------------------------------------------
// Runtime VCS Context Capture
// ---------------------------------------------------------------------------

use std::process::Command;

use crate::constants::vcs;

/// Capture VCS context (branch, commit, repo) from the git environment.
///
/// Pure function: state is owned by the caller, which should capture once
/// at its composition/entry point and inject the resulting value where needed.
#[must_use]
pub fn capture_vcs_context() -> VcsContext {
    let git_output = |args: &[&str]| {
        Command::new(vcs::GIT_COMMAND)
            .args(args)
            .output()
            .ok()
            .and_then(|o| {
                if o.status.success() {
                    Some(String::from_utf8_lossy(&o.stdout).trim().to_owned())
                } else {
                    None
                }
            })
    };

    let branch = git_output(&["rev-parse", "--abbrev-ref", vcs::GIT_REF_HEAD]);
    let commit = git_output(&["rev-parse", vcs::GIT_REF_HEAD]);
    let repo_id = git_output(&["config", "--get", "remote.origin.url"]);

    VcsContext::new(branch, commit, repo_id)
}

// ---------------------------------------------------------------------------
// Remote identity
// ---------------------------------------------------------------------------

/// Parse org and project name from a git remote URL.
///
/// Supports formats:
/// - `git@github.com:owner/repo.git`
/// - SSH-alias remotes like `github-neptor:owner/repo.git`
/// - `https://github.com/owner/repo.git`
/// - `https://github.com/owner/repo`
#[must_use]
pub fn parse_org_and_project_from_remote_url(url: &str) -> Option<(String, String)> {
    let url = url.trim();
    parse_ssh_remote(url).or_else(|| parse_https_remote(url))
}

/// Parse `git@host:owner/repo.git` and generic SSH-alias `host:owner/repo.git` remotes.
///
/// Why: remotes declared as SSH config aliases (e.g. `github-neptor:owner/repo.git`)
/// are the same SCP-style syntax as `git@host:...` and must resolve identically.
fn parse_ssh_remote(url: &str) -> Option<(String, String)> {
    let (host, path) = url.split_once(':')?;
    if host.trim().is_empty() || url.starts_with(':') {
        return None;
    }
    let (org, project) = path.trim_end_matches(".git").split_once('/')?;
    if org.is_empty() || project.is_empty() {
        return None;
    }
    Some((org.to_owned(), project.to_owned()))
}

/// Parse `https://host/owner/repo(.git)` style HTTP(S) remotes.
fn parse_https_remote(url: &str) -> Option<(String, String)> {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return None;
    }
    let segments: Vec<&str> = url.split("//").nth(1)?.split('/').skip(1).collect();
    let [org, project, ..] = segments.as_slice() else {
        return None;
    };
    let project = project.trim_end_matches(".git");
    if org.is_empty() || project.is_empty() {
        return None;
    }
    Some(((*org).to_owned(), project.to_owned()))
}
