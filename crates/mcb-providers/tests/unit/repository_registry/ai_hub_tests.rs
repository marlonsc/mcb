//! AI Hub repository registry adapter: managed-root lookup and absence.

use std::path::{Path, PathBuf};

use mcb_domain::ports::{
    RegisteredRepository, RepositoryRegistryProvider, RepositoryRegistrySnapshot,
};
use mcb_domain::registry::repository_registry::{
    RepositoryRegistryProviderConfig, list_repository_registry_providers,
    resolve_repository_registry_provider,
};
use mcb_providers::repository_registry::{AiHubRepositoryRegistry, managed_roots};
use mcb_utils::constants::DEFAULT_REPOSITORY_REGISTRY_PROVIDER;
use rstest::rstest;

#[rstest]
fn managed_roots_follow_ai_hub_lookup_order() {
    let roots = managed_roots(Some(Path::new("/h")), None);
    assert_eq!(
        roots,
        vec![
            PathBuf::from("/h/.local/bin"),
            PathBuf::from("/h/.local/share/mise/shims"),
            PathBuf::from("/h/.local/share/ai-hub/host-tools/current/bin"),
        ]
    );
}

#[rstest]
fn managed_roots_honour_xdg_data_home() {
    let roots = managed_roots(Some(Path::new("/h")), Some(Path::new("/data")));
    assert_eq!(
        roots.last(),
        Some(&PathBuf::from("/data/ai-hub/host-tools/current/bin"))
    );
}

#[rstest]
#[tokio::test]
async fn absent_ai_hub_is_unavailable_and_refuses_typed() {
    let empty = tempfile::tempdir().expect("temp dir");
    let registry = AiHubRepositoryRegistry::under_managed_roots(&[empty.path().to_path_buf()]);

    assert!(!registry.is_available());
    let error = registry.show(None).await.expect_err("no ai-hub executable");
    assert!(error.to_string().contains("ai-hub executable"), "{error}");
}

#[rstest]
fn ai_hub_provider_is_registered() {
    assert!(
        list_repository_registry_providers()
            .iter()
            .any(|(name, _)| *name == DEFAULT_REPOSITORY_REGISTRY_PROVIDER)
    );
    let provider = resolve_repository_registry_provider(&RepositoryRegistryProviderConfig::new(
        DEFAULT_REPOSITORY_REGISTRY_PROVIDER,
    ))
    .expect("ai-hub provider resolves");
    assert_eq!(
        provider.provider_name(),
        DEFAULT_REPOSITORY_REGISTRY_PROVIDER
    );
}

#[rstest]
#[case("git@github.com:Owner/Repo.git")]
#[case("https://github.com/owner/repo")]
#[case("github-alias:owner/repo.git")]
#[case("ssh://git@github.com/owner/repo.GIT")]
#[case("https://gitlab.com/mirror/repo")]
fn snapshot_matches_the_same_repository_through_any_remote(#[case] remote: &str) {
    let snapshot = RepositoryRegistrySnapshot {
        projects: [(
            "repo".to_owned(),
            RegisteredRepository {
                canonical_remote: Some("https://github.com/owner/repo.git".to_owned()),
                mirror_remotes: vec!["git@gitlab.com:mirror/repo.git".to_owned()],
            },
        )]
        .into(),
    };

    assert_eq!(snapshot.project_for_remote(remote), Some("repo"));
    assert_eq!(
        snapshot.project_for_remote("git@github.com:other/repo.git"),
        None
    );
}

/// An explicit home replaces the process home and XDG data home entirely:
/// only that home's managed roots are searched.
#[cfg(unix)]
#[rstest]
fn configured_home_confines_the_lookup() {
    use std::os::unix::fs::PermissionsExt;

    let home = tempfile::tempdir().expect("temp home");
    let config = RepositoryRegistryProviderConfig::new(DEFAULT_REPOSITORY_REGISTRY_PROVIDER)
        .with_home(home.path().to_string_lossy());
    let empty = resolve_repository_registry_provider(&config).expect("provider resolves");
    assert!(!empty.is_available());

    let bin = home.path().join(".local/bin");
    std::fs::create_dir_all(&bin).expect("managed root");
    let executable = bin.join("ai-hub");
    std::fs::write(&executable, "#!/bin/sh\nexit 1\n").expect("executable file");
    std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o755))
        .expect("executable mode");
    let installed = resolve_repository_registry_provider(&config).expect("provider resolves");
    assert!(installed.is_available());
}
