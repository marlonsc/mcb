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

/// Parse the owner and the repository path from a Git remote URL.
///
/// The owner is the first path segment and the repository path is everything
/// after it, so GitLab subgroups keep their full path
/// (`group/sub/repo` → `("group", "sub/repo")`). A trailing `.git` is removed
/// in any case. Supported forms:
/// - SCP-style `git@host:owner/repo.git` and SSH-config aliases `alias:owner/repo.git`;
/// - `ssh://`, `git://`, `http://` and `https://` URLs, with optional user and port.
///
/// Returns `None` for local paths (Windows drive paths included), `file://`
/// URLs and remotes without both parts.
#[must_use]
pub fn parse_org_and_project_from_remote_url(url: &str) -> Option<(String, String)> {
    let url = url.trim();
    let path = match url.split_once("://") {
        Some((scheme, rest)) => {
            if !matches!(
                scheme.to_ascii_lowercase().as_str(),
                "ssh" | "git" | "http" | "https"
            ) {
                return None;
            }
            let (authority, path) = rest.split_once('/')?;
            if authority.rsplit('@').next().is_none_or(str::is_empty) {
                return None;
            }
            path
        }
        None => {
            let (host, path) = url.split_once(':')?;
            // Why the drive check: `C:/repo` and `C:\repo` are Windows paths,
            // not SCP remotes on a host named `C`.
            let drive = host.len() == 1 && host.chars().all(|c| c.is_ascii_alphabetic());
            if host.is_empty() || host.contains('/') || drive {
                return None;
            }
            path
        }
    };
    let path = path.trim_matches('/');
    let path = strip_suffix_ignore_case(path, ".git").trim_end_matches('/');
    let (owner, repo) = path.split_once('/')?;
    if owner.is_empty() || repo.is_empty() {
        return None;
    }
    Some((owner.to_owned(), repo.to_owned()))
}

fn strip_suffix_ignore_case<'a>(value: &'a str, suffix: &str) -> &'a str {
    let split = value.len().saturating_sub(suffix.len());
    match value.get(split..) {
        Some(tail) if tail.eq_ignore_ascii_case(suffix) => &value[..split],
        _ => value,
    }
}
