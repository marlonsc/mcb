//! Coordinates in one UTF-8 source file.

use std::num::NonZeroUsize;

use serde::{Deserialize, Deserializer, Serialize};

fn one_based<'de, D: Deserializer<'de>>(input: D) -> Result<usize, D::Error> {
    NonZeroUsize::deserialize(input).map(NonZeroUsize::get)
}

/// Position in source code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Position {
    /// One-based line number.
    #[serde(deserialize_with = "one_based")]
    pub line: usize,
    /// One-based byte column.
    #[serde(deserialize_with = "one_based")]
    pub column: usize,
    /// Zero-based absolute byte offset.
    pub byte_offset: usize,
}

impl Position {
    /// Convert zero-based parser coordinates without changing the absolute offset.
    #[must_use]
    pub const fn from_zero_based(row: usize, column: usize, byte_offset: usize) -> Self {
        Self {
            line: row + 1,
            column: column + 1,
            byte_offset,
        }
    }
}

/// Half-open range in the original source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Bounds")]
pub struct Span {
    /// First byte in the range.
    pub start: Position,
    /// First byte after the range.
    pub end: Position,
}

#[derive(Deserialize)]
struct Bounds {
    start: Position,
    end: Position,
}

impl TryFrom<Bounds> for Span {
    type Error = &'static str;

    fn try_from(Bounds { start, end }: Bounds) -> Result<Self, Self::Error> {
        let ordered = if start.line == end.line {
            end.column.checked_sub(start.column) == end.byte_offset.checked_sub(start.byte_offset)
                && start.column <= end.column
        } else {
            start.line < end.line && start.byte_offset < end.byte_offset
        };
        if !ordered {
            return Err("inconsistent source coordinates");
        }
        Ok(Self { start, end })
    }
}

impl Span {
    /// Borrow the original text, rejecting invalid offsets and split UTF-8 characters.
    #[must_use]
    pub fn text(self, source: &str) -> Option<&str> {
        source.get(self.start.byte_offset..self.end.byte_offset)
    }
}
