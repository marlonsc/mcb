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

#[rstest]
#[case(usize::MAX, 0)]
#[case(0, usize::MAX)]
fn parser_coordinates_must_fit_one_based_indices(#[case] row: usize, #[case] column: usize) {
    assert_eq!(Position::from_zero_based(row, column, usize::MAX), None);
}

#[rstest]
fn largest_representable_coordinate_keeps_its_offset() -> TestResult {
    let last = usize::MAX - 1;
    let point = position(last, 0, usize::MAX)?;
    assert_eq!(point.line, usize::MAX);
    assert_eq!(point.byte_offset, usize::MAX);
    assert_eq!(position(0, last, last)?.column, usize::MAX);
    Ok(())
}

fn position(row: usize, column: usize, offset: usize) -> TestResult<Position> {
    Position::from_zero_based(row, column, offset).ok_or("coordinate overflow".into())
}

fn span(start: usize, end: usize) -> TestResult<Span> {
    Ok(Span {
        start: position(0, start, start)?,
        end: position(0, end, end)?,
    })
}

#[rstest]
fn file_import_needs_no_synthetic_declaration() -> TestResult {
    let import = Relationship {
        source: None,
        target: Symbol {
            kind: SymbolKind::Module,
            span: span(7, 9)?,
        },
        kind: RelationshipKind::Imports,
    };
    assert_eq!(import.target.span.text("import os"), Some("os"));
    Ok(())
}

#[rstest]
#[case(0, 1)]
#[case(2, 0)]
#[case(0, 3)]
fn invalid_byte_range_has_no_text(#[case] start: usize, #[case] end: usize) -> TestResult {
    assert_eq!(span(start, end)?.text("é"), None);
    Ok(())
}

#[rstest]
#[case("line")]
#[case("column")]
fn positions_are_one_based(#[case] coordinate: &str) -> TestResult {
    let mut position = serde_json::to_value(span(0, 1)?.start)?;
    position[coordinate] = 0.into();
    assert!(serde_json::from_value::<Position>(position).is_err());
    Ok(())
}

#[rstest]
#[case((0, 2, 2), (0, 0, 0))]
#[case((0, 1, 1), (0, 0, 2))]
#[case((1, 0, 1), (0, 2, 2))]
fn reversed_spans_are_rejected(
    #[case] start: (usize, usize, usize),
    #[case] end: (usize, usize, usize),
) -> TestResult {
    let invalid = Span {
        start: position(start.0, start.1, start.2)?,
        end: position(end.0, end.1, end.2)?,
    };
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
    let raw = serde_json::to_value(position(row, column, offset)?)?;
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
        start: position(0, 4, 4)?,
        end: position(row, column, offset)?,
    };
    let decoded = serde_json::from_value::<Span>(serde_json::to_value(range)?);
    assert_eq!(range.validate().is_ok(), valid);
    assert_eq!(decoded.is_ok(), valid);
    Ok(())
}

#[rstest]
fn native_ranges_reject_zero_columns_across_lines() -> TestResult {
    let mut range = span(0, 2)?;
    range.end = position(1, 0, 2)?;
    range.end.column = 0;
    assert!(range.validate().is_err());
    Ok(())
}

#[rstest]
fn same_line_calls_keep_distinct_byte_positions() -> TestResult {
    let function = |span| Symbol {
        kind: SymbolKind::Function,
        span,
    };
    let source = Some(function(span(3, 4)?));
    let call = |target| Relationship {
        source,
        target: function(target),
        kind: RelationshipKind::Calls,
    };
    let first = call(span(9, 11)?);
    let second = call(span(15, 17)?);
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
