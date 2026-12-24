//! VCS and git-related constants.

/// Git command name.
pub const GIT_COMMAND: &str = "git";

/// AI Hub executable, owner of the host repository registry (ADR-060).
pub const AI_HUB_COMMAND: &str = "ai-hub";

/// Roots AI Hub installs its executables into, in lookup order, relative to
/// `$HOME` or to the XDG data home (ADR-060). Mirrors AI Hub's
/// `host_runtime.user_bin.managed_roots`; the caller's `PATH` is never read.
pub const AI_HUB_MANAGED_HOME_ROOTS: [&str; 2] = [".local/bin", ".local/share/mise/shims"];

/// Deadline of one AI Hub registry call; past it the child is stopped and
/// discovery falls back to the Git origin (ADR-060).
pub const AI_HUB_COMMAND_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

/// Managed AI Hub root relative to the XDG data home (ADR-060).
pub const AI_HUB_MANAGED_DATA_ROOT: &str = "ai-hub/host-tools/current/bin";

/// XDG data home relative to `$HOME` when `XDG_DATA_HOME` is unset.
pub const XDG_DATA_HOME_DEFAULT: &str = ".local/share";

/// Git HEAD reference name.
pub const GIT_REF_HEAD: &str = "HEAD";

/// Weight applied to the file-count term in impact score calculation.
pub const IMPACT_FILE_COUNT_WEIGHT: f64 = 10.0;

/// Weight applied to the change-count term in impact score calculation.
pub const IMPACT_CHANGE_COUNT_WEIGHT: f64 = 5.0;

/// Maximum impact score (clamped upper bound).
pub const MAX_IMPACT_SCORE: f64 = 100.0;
