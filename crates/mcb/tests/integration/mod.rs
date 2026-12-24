//! Integration tests — `cargo test -p mcb --test integration`

mod mcp_commands;
#[path = "process_lock_integration.rs"]
mod process_lock;
mod startup_smoke_integration;
mod stdio_transport_integration;

/// Environment confining a spawned `mcb` to a nonexistent home beside its test
/// database (ADR-060): the AI Hub registry adapter searches only that home's
/// managed roots, so a test never reaches the host's `ai-hub` or writes the
/// operator's repository registry.
#[must_use]
pub fn isolated_home_env(test_db: &std::path::Path) -> [(&'static str, std::path::PathBuf); 3] {
    // Why not created: a home that does not exist has no managed roots at
    // all, which is exactly the isolation wanted.
    let home = test_db.with_extension("home");
    [
        ("XDG_DATA_HOME", home.join(".local/share")),
        ("XDG_CONFIG_HOME", home.join(".config")),
        ("HOME", home),
    ]
}
