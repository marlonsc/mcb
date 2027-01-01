//! Public semantic extraction contract.

use mcb_domain::entities::code::{Relationship, RelationshipKind, Symbol, SymbolKind};
use mcb_domain::ports::SemanticExtractorProvider;
use mcb_domain::utils::tests::utils::TestResult;
use mcb_domain::value_objects::{Position, Span};
use rstest::rstest;

#[rstest]
fn provider_supports_dynamic_dispatch() {
    fn check<T: Send + Sync + ?Sized>() {}
    check::<dyn SemanticExtractorProvider>();
}

fn span(start: usize, end: usize) -> Span {
    Span {
        start: Position::from_zero_based(0, start, start),
        end: Position::from_zero_based(0, end, end),
    }
}

#[rstest]
fn file_import_needs_no_synthetic_declaration() {
    let import = Relationship {
        source: None,
        target: Symbol {
            kind: SymbolKind::Module,
            span: span(7, 9),
        },
        kind: RelationshipKind::Imports,
    };
    assert_eq!(import.target.span.text("import os"), Some("os"));
}

#[rstest]
#[case(0, 1)]
#[case(2, 0)]
#[case(0, 3)]
fn invalid_byte_range_has_no_text(#[case] start: usize, #[case] end: usize) {
    assert_eq!(span(start, end).text("é"), None);
}

#[rstest]
#[case("line")]
#[case("column")]
fn positions_are_one_based(#[case] coordinate: &str) -> TestResult {
    let mut position = serde_json::to_value(span(0, 1).start)?;
    position[coordinate] = 0.into();
    assert!(serde_json::from_value::<Position>(position).is_err());
    Ok(())
}

#[rstest]
#[case(span(2, 0))]
#[case(Span { end: Position::from_zero_based(0, 0, 2), ..span(1, 2) })]
#[case(Span { start: Position::from_zero_based(1, 0, 1), ..span(1, 2) })]
fn reversed_spans_are_rejected(#[case] invalid: Span) -> TestResult {
    assert!(invalid.validate().is_err());
    assert!(serde_json::from_value::<Span>(serde_json::to_value(invalid)?).is_err());
    Ok(())
}

#[rstest]
#[case(0, 6, 0)]
#[case(0, 0, 1)]
#[case(2, 0, 1)]
#[case(1, 2, 2)]
#[case(usize::MAX - 1, 3, usize::MAX)]
fn impossible_positions_are_rejected(
    #[case] row: usize,
    #[case] column: usize,
    #[case] offset: usize,
) -> TestResult {
    let raw = serde_json::to_value(Position::from_zero_based(row, column, offset))?;
    assert!(serde_json::from_value::<Position>(raw).is_err());
    Ok(())
}

#[rstest]
#[case(2, 0, 5, false)]
#[case(1, 2, 6, false)]
#[case(2, 2, 8, true)]
#[case(0, 4, 4, true)]
fn range_must_fit_line_breaks_and_final_column(
    #[case] row: usize,
    #[case] column: usize,
    #[case] offset: usize,
    #[case] valid: bool,
) -> TestResult {
    let range = Span {
        start: Position::from_zero_based(0, 4, 4),
        end: Position::from_zero_based(row, column, offset),
    };
    let decoded = serde_json::from_value::<Span>(serde_json::to_value(range)?);
    assert_eq!(range.validate().is_ok(), valid);
    assert_eq!(decoded.is_ok(), valid);
    Ok(())
}

#[rstest]
fn native_ranges_reject_zero_columns_across_lines() {
    let mut range = span(0, 2);
    range.end = Position::from_zero_based(1, 0, 2);
    range.end.column = 0;
    assert!(range.validate().is_err());
}

#[rstest]
fn same_line_calls_keep_distinct_byte_positions() -> TestResult {
    let function = |start, end| Symbol {
        kind: SymbolKind::Function,
        span: span(start, end),
    };
    let call = |start| Relationship {
        source: Some(function(3, 4)),
        target: function(start, start + 2),
        kind: RelationshipKind::Calls,
    };
    let first = call(9);
    let second = call(15);
    let content = "fn a() { é(); é(); }";
    assert_eq!(first.target.span.text(content), Some("é"));
    assert_eq!(second.target.span.text(content), Some("é"));
    assert_eq!(first.source, second.source);
    assert_eq!(first.target.span.start.line, 1);
    assert_eq!(first.target.span.start.column, 10);
    assert_eq!(second.target.span.start.byte_offset, 15);
    assert_ne!(first, second);
    let calls = [first, second];
    let bytes = serde_json::to_vec(&calls)?;
    assert_eq!(serde_json::from_slice::<[Relationship; 2]>(&bytes)?, calls);
    Ok(())
}
