//! Integration tests for AST parsing and query execution
//!
//! These tests verify that:
//! - RCA parsers can parse multiple languages via `action()`
//! - `guess_language()` correctly detects languages
//! - AST queries can match patterns in code
//! - The unified AST format works correctly
//!
//! Using rust-code-analysis (RCA) directly - NO wrappers.

use rstest::rstest;
use std::path::Path;

use mcb_domain::utils::tests::utils::TestResult;
use mcb_validate::ast::{
    AstDecoder, AstNode, AstQuery, AstQueryBuilder, AstQueryPatterns, QueryCondition,
};
use rust_code_analysis::{Callback, LANG, ParserTrait, action, find, guess_language};

// ==================== RCA Callback for Parsing Tests ====================

/// Simple callback that returns the root node kind
struct RootKindCallback;

impl Callback for RootKindCallback {
    type Res = String;
    type Cfg = ();

    fn call<T: ParserTrait>(_cfg: Self::Cfg, parser: &T) -> Self::Res {
        parser.get_root().kind().to_owned()
    }
}

/// Callback that checks if a specific node type exists
struct HasNodeCallback;

impl Callback for HasNodeCallback {
    type Res = bool;
    type Cfg = String; // node type to find

    fn call<T: ParserTrait>(node_type: Self::Cfg, parser: &T) -> Self::Res {
        if let Some(nodes) = find(parser, &[node_type]) {
            !nodes.is_empty()
        } else {
            false
        }
    }
}

// ==================== Language Detection Tests (using RCA guess_language) ====================

#[rstest]
#[case(b"fn main() {}" as &[u8], "main.rs", Some(LANG::Rust))]
#[case(b"def main(): pass" as &[u8], "script.py", Some(LANG::Python))]
#[case(b"some content" as &[u8], "unknown.xyz", None)]
fn language_detection_exact(
    #[case] code: &[u8],
    #[case] file: &str,
    #[case] expected: Option<LANG>,
) {
    let (lang, _) = guess_language(code, Path::new(file));
    assert_eq!(lang, expected);
}

#[rstest]
#[case(b"function main() {}" as &[u8], "app.js", false)]
#[case(b"function main(): void {}" as &[u8], "component.ts", true)]
fn language_detection_js_family(#[case] code: &[u8], #[case] file: &str, #[case] is_ts: bool) {
    let (lang, _) = guess_language(code, Path::new(file));
    if is_ts {
        assert!(matches!(lang, Some(LANG::Typescript | LANG::Tsx)));
    } else {
        assert!(matches!(lang, Some(LANG::Javascript | LANG::Mozjs)));
    }
}

// Note: Go is not supported by rust-code-analysis
// Go tests removed as LANG::Go doesn't exist

// ==================== Rust Parser Tests (using RCA action) ====================

#[rstest]
#[case(
    LANG::Rust,
    br#"
fn hello_world() {
    println!("Hello, World!");
}
"# as &[u8],
    "test.rs",
    "source_file"
)]
#[case(
    LANG::Python,
    br#"
def hello_world():
    print("Hello, World!")
"# as &[u8],
    "test.py",
    "module"
)]
#[case(
    LANG::Javascript,
    br#"
function helloWorld() {
    console.log("Hello, World!");
}
"# as &[u8],
    "test.js",
    "program"
)]
#[case(
    LANG::Typescript,
    b"
function greet(name: string): string {
    return `Hello, ${name}!`;
}

interface Person {
    name: string;
    age: number;
}
" as &[u8],
    "test.ts",
    "program"
)]
#[case(
    LANG::Rust,
    b"
pub struct MyService {
    name: String,
    value: i32,
}

impl MyService {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            value: 0,
        }
    }
}
" as &[u8],
    "test.rs",
    "source_file"
)]
#[case(
    LANG::Python,
    b"
class MyService:
    def __init__(self, name: str):
        self.name = name
        self.value = 0

    def get_name(self) -> str:
        return self.name
" as &[u8],
    "test.py",
    "module"
)]
#[case(
    LANG::Javascript,
    b"
const add = (a, b) => a + b;
const multiply = (a, b) => {
    return a * b;
};
" as &[u8],
    "test.js",
    "program"
)]
fn parser_root_kind(
    #[case] lang: LANG,
    #[case] code: &[u8],
    #[case] file: &str,
    #[case] expected_root_kind: &str,
) {
    let root_kind = action::<RootKindCallback>(&lang, code.to_vec(), Path::new(file), None, ());
    assert_eq!(root_kind, expected_root_kind);
}

#[rstest]
#[case(
    LANG::Rust,
    br#"
fn risky_function() {
    let value = Some(42);
    let unwrapped = value.unwrap();
    println!("{}", unwrapped);
}
"# as &[u8],
    "test.rs",
    "function_item"
)]
#[case(
    LANG::Rust,
    b"
pub struct MyService {
    name: String,
    value: i32,
}

impl MyService {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            value: 0,
        }
    }
}
" as &[u8],
    "test.rs",
    "struct_item"
)]
#[case(
    LANG::Python,
    b"
class MyService:
    def __init__(self, name: str):
        self.name = name
        self.value = 0

    def get_name(self) -> str:
        return self.name
" as &[u8],
    "test.py",
    "class_definition"
)]
#[case(
    LANG::Javascript,
    b"
const add = (a, b) => a + b;
const multiply = (a, b) => {
    return a * b;
};
" as &[u8],
    "test.js",
    "arrow_function"
)]
fn parser_finds_node(
    #[case] lang: LANG,
    #[case] code: &[u8],
    #[case] file: &str,
    #[case] node_type: &str,
) {
    let has_node = action::<HasNodeCallback>(
        &lang,
        code.to_vec(),
        Path::new(file),
        None,
        node_type.into(),
    );
    assert!(has_node, "Should find {node_type} node");
}

// ==================== Python Parser Tests ====================

// ==================== Python/JavaScript/TypeScript Parser Tests ====================

// ==================== AST Query Tests ====================

#[rstest]
fn test_ast_query_builder() {
    let query = AstQueryBuilder::new("rust", "function_item")
        .with_condition(QueryCondition::Custom {
            name: "has_no_docstring".to_owned(),
        })
        .message("Function needs documentation")
        .severity("warning")
        .build();

    assert_eq!(query.language, "rust");
    assert_eq!(query.node_type, "function_item");
    assert_eq!(query.message, "Function needs documentation");
    assert_eq!(query.severity, "warning");
    assert_eq!(query.conditions.len(), 1);
}

#[rstest]
fn test_ast_query_patterns_undocumented_functions() {
    let query = AstQueryPatterns::undocumented_functions("rust");
    assert_eq!(query.language, "rust");
    assert_eq!(query.node_type, "function_item");
    assert_eq!(query.message, "Functions must be documented");
    assert_eq!(query.severity, "warning");
}

#[rstest]
fn test_ast_query_patterns_unwrap_usage() {
    let query = AstQueryPatterns::unwrap_usage("rust");
    assert_eq!(query.language, "rust");
    assert_eq!(query.node_type, "call_expression");
    assert_eq!(query.message, "Avoid unwrap() in production code");
    assert_eq!(query.severity, "error");
}

#[rstest]
fn test_ast_query_patterns_async_functions() {
    let query = AstQueryPatterns::async_functions("rust");
    assert_eq!(query.language, "rust");
    assert_eq!(query.node_type, "function_item");
    assert_eq!(query.message, "Async function detected");
    assert_eq!(query.severity, "info");
}

fn parse_tree(language: &tree_sitter::Language, source: &str) -> TestResult<tree_sitter::Tree> {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(language)?;
    let tree = parser.parse(source, None).ok_or("missing syntax tree")?;
    assert!(!tree.root_node().has_error());
    Ok(tree)
}

fn rust_ast(source: &str) -> TestResult<AstNode> {
    let tree = parse_tree(&tree_sitter_rust::LANGUAGE.into(), source)?;
    AstDecoder::decode_tree(&tree, source).ok_or("invalid Rust syntax coordinates".into())
}

#[rstest]
#[case("B(")]
#[case("é)")]
fn decoder_rejects_invalid_source_ranges(#[case] source: &str) -> TestResult {
    let tree = parse_tree(&tree_sitter_python::LANGUAGE.into(), "B()")?;
    assert!(AstDecoder::decode_tree(&tree, source).is_none());
    Ok(())
}

#[rstest]
fn python_call_sites_keep_identifier_offsets() -> TestResult {
    let source =
        "from lib import B\n\ndef A():\n    return B() + B()\n\ndef C():\n    return A()\n";
    let tree = parse_tree(&tree_sitter_python::LANGUAGE.into(), source)?;
    let ast = AstDecoder::decode_tree(&tree, source).ok_or("invalid Python coordinates")?;
    let calls = AstQuery::new("python", "call", "Call", "info").execute(&ast);
    assert_eq!(calls.len(), 3);
    for (call, (name, offset)) in calls.iter().zip([("B", 39), ("B", 45), ("A", 70)]) {
        let target = &call.node.children[0];
        assert_eq!(target.kind, "identifier");
        assert_eq!(target.span.text(source), Some(name));
        assert_eq!(target.span.start.byte_offset, offset);
        assert_eq!(target.span.end.byte_offset, offset + name.len());
    }
    Ok(())
}

#[rstest]
fn test_ast_query_node_type_matching() -> TestResult {
    let query = AstQuery::new("rust", "identifier", "Found identifier", "info");

    let source = "fn test_fn() {}";
    let violations = query.execute(&rust_ast(source)?);
    assert_eq!(violations.len(), 1, "Should match identifier node");
    assert!(violations[0].message.contains("Found identifier"));
    Ok(())
}

#[rstest]
fn test_ast_query_no_match() -> TestResult {
    let query = AstQuery::new("rust", "function_item", "Found function", "info");

    let source = "const TEST: usize = 0;";
    let violations = query.execute(&rust_ast(source)?);
    assert_eq!(violations.len(), 0, "Should not match non-function node");
    Ok(())
}

#[rstest]
#[case("function_item", "café")]
#[case("string_literal", "olé")]
fn decoded_names_follow_the_node_kind(#[case] kind: &str, #[case] name: &str) -> TestResult {
    let ast = rust_ast("fn café() { let message = \"olé\"; }")?;
    let hits = AstQuery::new("rust", kind, "Name", "info").execute(&ast);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].node.name.as_deref(), Some(name));
    Ok(())
}

#[rstest]
fn test_ast_query_recursive_matching() -> TestResult {
    let query = AstQuery::new("rust", "identifier", "Found identifier", "info");

    let source = "\nfn café() { é(); é(); }";
    let violations = query.execute(&rust_ast(source)?);
    assert_eq!(violations.len(), 3);
    for (hit, (column, name)) in violations.iter().zip([(4, "café"), (14, "é"), (20, "é")]) {
        let span = hit.node.span;
        assert_eq!((span.start.line, span.start.column), (2, column));
        assert_eq!(span.text(source), Some(name));
        assert_eq!(hit.node.name.as_deref(), Some(name));
    }
    Ok(())
}

// ==================== Query Condition Tests ====================

#[rstest]
fn test_query_condition_has_child() -> TestResult {
    let query = AstQueryBuilder::new("rust", "function_item")
        .with_condition(QueryCondition::HasChild {
            child_type: "block".to_owned(),
        })
        .message("Function has block")
        .severity("info")
        .build();

    let source = "fn test_fn() {}";
    let violations = query.execute(&rust_ast(source)?);
    assert_eq!(
        violations.len(),
        1,
        "Should match function with block child"
    );
    Ok(())
}

#[rstest]
fn test_query_condition_no_child() -> TestResult {
    let query = AstQueryBuilder::new("rust", "function_item")
        .with_condition(QueryCondition::NoChild {
            child_type: "unsafe_block".to_owned(),
        })
        .message("Safe function")
        .severity("info")
        .build();

    let source = "fn test_fn() {}";
    let violations = query.execute(&rust_ast(source)?);
    assert_eq!(
        violations.len(),
        1,
        "Should match function without unsafe block"
    );
    Ok(())
}

// ==================== Multi-Language Query Tests ====================

#[rstest]
#[case("python", "function_definition")]
#[case("javascript", "function_declaration")]
#[case("go", "function_declaration")]
fn undocumented_function_query_patterns(#[case] language: &str, #[case] node_type: &str) {
    let query = AstQueryPatterns::undocumented_functions(language);
    assert_eq!(query.language, language);
    assert_eq!(query.node_type, node_type);
}
