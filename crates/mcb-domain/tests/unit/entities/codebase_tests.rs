//! Unit tests for Codebase entities
//!
//! Tests the `CodebaseSnapshot` and `FileSnapshot` entities, including
//! change tracking functionality.

use rstest::{fixture, rstest};
use std::collections::HashMap;

use mcb_domain::entities::codebase::{CodebaseSnapshot, FileSnapshot, SnapshotChanges};

#[fixture]
fn default_file() -> FileSnapshot {
    FileSnapshot {
        id: "file-001".to_owned(),
        path: "src/main.rs".to_owned(),
        modified_at: 1640995200,
        size: 1024,
        hash: "abc123".to_owned(),
        language: "rust".to_owned(),
    }
}

#[rstest]
fn file_snapshot_creation(default_file: FileSnapshot) {
    assert_eq!(default_file.path, "src/main.rs");
    assert_eq!(default_file.modified_at, 1640995200);
    assert_eq!(default_file.size, 1024);
}

#[rstest]
#[case(false)]
#[case(true)]
fn codebase_snapshot_creation(#[case] multiple_files: bool) {
    let mut files = HashMap::new();

    files.insert(
        "src/main.rs".to_owned(),
        FileSnapshot {
            id: "file-main-2".to_owned(),
            path: "src/main.rs".to_owned(),
            modified_at: 1640995200,
            size: 1024,
            hash: "abc123".to_owned(),
            language: "rust".to_owned(),
        },
    );

    if multiple_files {
        files.insert(
            "src/lib.rs".to_owned(),
            FileSnapshot {
                id: "file-lib".to_owned(),
                path: "src/lib.rs".to_owned(),
                modified_at: 1641081600,
                size: 2048,
                hash: "def456".to_owned(),
                language: "rust".to_owned(),
            },
        );

        files.insert(
            "Cargo.toml".to_owned(),
            FileSnapshot {
                id: "file-cargo".to_owned(),
                path: "Cargo.toml".to_owned(),
                modified_at: 1640995200,
                size: 512,
                hash: "toml123".to_owned(),
                language: "toml".to_owned(),
            },
        );
    }

    let snapshot = CodebaseSnapshot {
        id: if multiple_files {
            "multi-file-snapshot".to_owned()
        } else {
            "snapshot-001".to_owned()
        },
        created_at: if multiple_files {
            1641081600
        } else {
            1640995200
        },
        collection: if multiple_files {
            "test-project".to_owned()
        } else {
            "my-project".to_owned()
        },
        files: files.clone(),
        total_files: files.len(),
        total_size: files.values().map(|f| f.size).sum(),
    };

    assert_eq!(snapshot.total_files, if multiple_files { 3 } else { 1 });
    assert_eq!(
        snapshot.total_size,
        if multiple_files { 3584 } else { 1024 }
    );
    assert_eq!(snapshot.files.len(), if multiple_files { 3 } else { 1 });
    assert!(snapshot.files.contains_key("src/main.rs"));
    if multiple_files {
        assert!(snapshot.files.contains_key("src/lib.rs"));
        assert!(snapshot.files.contains_key("Cargo.toml"));
    }
}

#[rstest]
#[case(vec![], vec![], vec![], false, 0)]
#[case(vec!["new_file.rs", "another.rs"], vec![], vec![], true, 2)]
#[case(vec!["new.rs"], vec!["changed.rs", "updated.rs"], vec!["deleted.rs"], true, 4)]
#[case(vec![], vec!["modified1.rs", "modified2.rs", "modified3.rs"], vec![], true, 3)]
#[case(vec![], vec![], vec!["gone1.rs", "gone2.rs"], true, 2)]
fn snapshot_changes_variants(
    #[case] added: Vec<&str>,
    #[case] modified: Vec<&str>,
    #[case] removed: Vec<&str>,
    #[case] expected_has_changes: bool,
    #[case] expected_total: usize,
) {
    let changes = SnapshotChanges {
        added: added.into_iter().map(ToOwned::to_owned).collect(),
        modified: modified.into_iter().map(ToOwned::to_owned).collect(),
        removed: removed.into_iter().map(ToOwned::to_owned).collect(),
    };

    assert_eq!(changes.has_changes(), expected_has_changes);
    assert_eq!(changes.total_changes(), expected_total);
}

mod context {
    use std::sync::Arc;
    use std::time::UNIX_EPOCH;

    use mcb_domain::entities::WorkflowState;
    use mcb_domain::entities::code::{RelationshipKind, Symbol, SymbolKind};
    use mcb_domain::entities::codebase::{
        CodeEdge, CodeGraph, CodeNode, ContextFreshness, ContextSnapshot, Direction, GraphData,
        GraphRevision, ScopeFilter, ScopeSelection,
    };
    use mcb_domain::value_objects::{GraphId, NodeId, Position, ProjectId, Span, WorktreeId};
    use rstest::rstest;

    fn span(offset: usize) -> Span {
        Span {
            start: Position::from_zero_based(0, offset, offset),
            end: Position::from_zero_based(0, offset + 1, offset + 1),
        }
    }

    fn graph_data() -> GraphData {
        let a = NodeId::new();
        let b = NodeId::new();
        let node = |id, offset| CodeNode {
            id,
            file: "lib.py".into(),
            name: "f".into(),
            symbol: Symbol {
                kind: SymbolKind::Function,
                span: span(offset),
            },
        };
        let call = |offset| CodeEdge {
            kind: RelationshipKind::Calls,
            file: "lib.py".into(),
            span: span(offset),
        };
        GraphData {
            origin: GraphRevision {
                revision: GraphId::new(),
                project_id: ProjectId::new(),
                worktree_id: WorktreeId::new(),
                timestamp: UNIX_EPOCH,
                file_hash: "local-content".into(),
            },
            nodes: vec![node(a, 0), node(b, 2)],
            edges: vec![
                (a, b, call(4)),
                (a, b, call(8)),
                (b, a, call(12)),
                (a, a, call(16)),
            ],
        }
    }

    #[test]
    fn identical_imports_keep_revision_ordinals() -> mcb_domain::Result<()> {
        let mut data = graph_data();
        let from = data.nodes[0].id;
        let to = data.nodes[1].id;
        let first = data.edges.len();
        for _ in 0..2 {
            let import = CodeEdge {
                kind: RelationshipKind::Imports,
                file: "lib.py".into(),
                span: span(20),
            };
            data.edges.push((from, to, import));
        }
        let graph = CodeGraph::try_from(data)?;
        let restored: CodeGraph = serde_json::from_value(serde_json::to_value(&graph)?)?;
        assert_eq!(graph.origin().revision, restored.origin().revision);
        for revision in [&graph, &restored] {
            for (node, direction, other) in [
                (from, Direction::Outgoing, to),
                (to, Direction::Incoming, from),
            ] {
                let mut imports: Vec<_> = revision
                    .occurrences(node, direction)?
                    .filter(|(_, _, edge)| edge.kind == RelationshipKind::Imports)
                    .map(|(id, endpoint, _)| (id.ordinal(), endpoint))
                    .collect();
                imports.sort_unstable();
                assert_eq!(imports, [(first, other), (first + 1, other)]);
            }
        }
        Ok(())
    }

    #[test]
    fn snapshot_preserves_occurrences_and_identity() -> mcb_domain::Result<()> {
        let data = graph_data();
        let scope = ScopeFilter {
            project_id: data.origin.project_id,
            worktree_id: data.origin.worktree_id,
            selection: ScopeSelection::File("lib.py".into()),
        };
        let first = data.nodes[0].id;
        let second = data.nodes[1].id;
        let revision = data.origin.revision;
        let version = 7;
        let expected = serde_json::to_value(&data)?;
        let snapshot = ContextSnapshot::capture(
            Arc::new(CodeGraph::try_from(data)?),
            WorkflowState::Initializing,
            ContextFreshness::Fresh,
            Vec::new(),
            "head".into(),
            scope.clone(),
            version,
        )?;
        let mut json = serde_json::to_value(&snapshot)?;
        let restored: ContextSnapshot = serde_json::from_value(json.clone())?;
        assert_eq!(snapshot.id(), restored.id());
        assert_eq!(restored.version(), version);
        assert_eq!(restored.graph().origin().revision, revision);
        assert_eq!(restored.graph().origin().timestamp, UNIX_EPOCH);
        assert_eq!(restored.project_id(), scope.project_id);
        assert_eq!(restored.worktree_id(), scope.worktree_id);
        assert_eq!(restored.scope(), &scope);
        assert_eq!(serde_json::to_value(restored.graph())?, expected);
        for graph in [snapshot.graph(), restored.graph()] {
            let mut callers: Vec<_> = graph
                .occurrences(second, Direction::Incoming)?
                .map(|(_, id, edge)| (id, edge.span.start.byte_offset))
                .collect();
            callers.sort_unstable();
            assert_eq!(callers, [(first, 4), (first, 8)]);
            let mut callees: Vec<_> = graph
                .occurrences(first, Direction::Outgoing)?
                .map(|(_, id, edge)| (edge.span.start.byte_offset, id))
                .collect();
            callees.sort_unstable();
            assert_eq!(callees, [(4, second), (8, second), (16, first)]);
            assert!(
                graph
                    .occurrences(NodeId::new(), Direction::Incoming)
                    .is_err()
            );
        }
        let mut advanced = json.clone();
        advanced["version"] = (restored.version() + 1).into();
        assert!(serde_json::from_value::<ContextSnapshot>(advanced).is_err());
        let mut changed = json.clone();
        changed["graph"]["file_hash"] = "edited".into();
        assert!(serde_json::from_value::<ContextSnapshot>(changed).is_err());
        let mut later = json.clone();
        later["timestamp"]["secs_since_epoch"] = 1.into();
        assert!(serde_json::from_value::<ContextSnapshot>(later).is_err());
        let mut foreign = json.clone();
        foreign["scope"]["project_id"] = serde_json::to_value(ProjectId::new())?;
        assert!(serde_json::from_value::<ContextSnapshot>(foreign).is_err());
        let mut moved = json.clone();
        moved["scope"]["worktree_id"] = serde_json::to_value(WorktreeId::new())?;
        assert!(serde_json::from_value::<ContextSnapshot>(moved).is_err());
        json["graph"]["worktree_id"] = serde_json::to_value(WorktreeId::new())?;
        assert!(serde_json::from_value::<ContextSnapshot>(json).is_err());
        Ok(())
    }

    #[test]
    fn snapshot_refuses_an_unrelated_scope() -> mcb_domain::Result<()> {
        let data = graph_data();
        let project = data.origin.project_id;
        let worktree = data.origin.worktree_id;
        let graph = Arc::new(CodeGraph::try_from(data)?);
        for (project_id, worktree_id, file) in [
            (project, worktree, "../lib.py"),
            (project, worktree, "other.py"),
            (ProjectId::new(), worktree, "lib.py"),
            (project, WorktreeId::new(), "lib.py"),
        ] {
            let snapshot = ContextSnapshot::capture(
                Arc::clone(&graph),
                WorkflowState::Initializing,
                ContextFreshness::Fresh,
                Vec::new(),
                "head".into(),
                ScopeFilter {
                    project_id,
                    worktree_id,
                    selection: ScopeSelection::File(file.into()),
                },
                1,
            );
            assert!(snapshot.is_err());
        }
        Ok(())
    }

    #[rstest]
    #[case::reversed_node(true, true)]
    #[case::zero_column_node(true, false)]
    #[case::reversed_edge(false, true)]
    #[case::zero_column_edge(false, false)]
    fn invalid_span_is_rejected_before_publication(
        #[case] declaration: bool,
        #[case] reversed: bool,
    ) -> mcb_domain::Result<()> {
        let mut data = graph_data();
        let location = if declaration {
            &mut data.nodes[0].symbol.span
        } else {
            &mut data.edges[0].2.span
        };
        if reversed {
            std::mem::swap(&mut location.start, &mut location.end);
        } else {
            location.start.column = 0;
        }
        let encoded = serde_json::to_value(&data)?;
        assert!(serde_json::from_value::<CodeGraph>(encoded).is_err());
        assert!(CodeGraph::try_from(data).is_err());
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn graph_rejects_unserializable_path_on_isolated_node() {
        use std::ffi::OsString;
        use std::os::unix::ffi::OsStringExt;

        let mut data = graph_data();
        data.edges.clear();
        data.nodes[0].file = OsString::from_vec(vec![0xff]).into();
        assert!(serde_json::to_value(&data.nodes[0].file).is_err());
        assert!(CodeGraph::try_from(data).is_err());
    }

    #[test]
    fn graph_rejects_unserializable_timestamp() {
        let mut data = graph_data();
        data.origin.timestamp = UNIX_EPOCH - std::time::Duration::from_secs(1);
        assert!(serde_json::to_value(data.origin.timestamp).is_err());
        assert!(CodeGraph::try_from(data).is_err());
    }

    #[test]
    fn invalid_graph_cannot_be_published() {
        let mut empty = graph_data();
        empty.origin.file_hash.clear();
        assert!(CodeGraph::try_from(empty).is_err());
        let mut escape = graph_data();
        escape.nodes[0].file = "../other.py".into();
        assert!(CodeGraph::try_from(escape).is_err());
        let mut foreign = graph_data();
        foreign.edges[0].2.file = "other.py".into();
        assert!(CodeGraph::try_from(foreign).is_err());
        let mut dangling = graph_data();
        dangling.edges[0].1 = NodeId::new();
        assert!(CodeGraph::try_from(dangling).is_err());
        let mut duplicate = graph_data();
        duplicate.nodes[1].id = duplicate.nodes[0].id;
        assert!(CodeGraph::try_from(duplicate).is_err());
    }
}
