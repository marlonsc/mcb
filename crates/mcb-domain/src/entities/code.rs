//! Semantic occurrences in one source file.

use serde::{Deserialize, Serialize};

use crate::value_objects::Span;

/// Language-independent categories shared by extractors and graph consumers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SymbolKind {
    /// A function or method.
    Function,
    /// A class declaration.
    Class,
    /// A structure declaration.
    Struct,
    /// A module or package.
    Module,
    /// A variable binding.
    Variable,
}

/// A declaration or reference. Its name is the text covered by the span.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Symbol {
    /// Semantic category, independent of the parser's node names.
    pub kind: SymbolKind,
    /// Exact identifier occurrence in the input.
    pub span: Span,
}

/// Direction and meaning of a semantic edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RelationshipKind {
    /// Invokes a function or method.
    Calls,
    /// Imports a module or symbol.
    Imports,
    /// Refers to a type.
    ReferencesType,
    /// Passes data to another symbol.
    FlowsTo,
}

/// One directed occurrence, including repeated uses of the same target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Relationship {
    /// Enclosing declaration, or `None` for an occurrence at file scope.
    pub source: Option<Symbol>,
    /// Reference at the use site, even when the definition is external.
    pub target: Symbol,
    /// Semantics of this occurrence.
    pub kind: RelationshipKind,
}
