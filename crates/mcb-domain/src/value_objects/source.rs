//! Coordinates in one UTF-8 source file.

use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct Coordinates {
    line: usize,
    column: usize,
    byte_offset: usize,
}

/// Position in source code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Coordinates")]
pub struct Position {
    /// One-based line number.
    pub line: usize,
    /// One-based byte column.
    pub column: usize,
    /// Zero-based absolute byte offset.
    pub byte_offset: usize,
}

impl TryFrom<Coordinates> for Position {
    type Error = &'static str;

    fn try_from(raw: Coordinates) -> Result<Self, Self::Error> {
        let position = Self {
            line: raw.line,
            column: raw.column,
            byte_offset: raw.byte_offset,
        };
        position.checked_after(Self::ORIGIN)
    }
}

impl Position {
    const ORIGIN: Self = Self {
        line: 1,
        column: 1,
        byte_offset: 0,
    };

    // Each intervening line break consumes at least one byte.
    fn checked_after(self, start: Self) -> Result<Self, &'static str> {
        let error = "inconsistent source coordinates";
        let bytes = self
            .byte_offset
            .checked_sub(start.byte_offset)
            .ok_or(error)?;
        let lines = self.line.checked_sub(start.line).ok_or(error)?;
        let fits = if lines == 0 {
            self.column.checked_sub(start.column) == Some(bytes)
        } else {
            let last_line = self.column.checked_sub(1).ok_or(error)?;
            bytes.checked_sub(lines).is_some_and(|n| n >= last_line)
        };
        fits.then_some(self).ok_or(error)
    }

    /// Convert zero-based parser coordinates without changing the absolute offset.
    /// Returns `None` when the one-based line or column would overflow.
    #[must_use]
    pub const fn from_zero_based(row: usize, column: usize, byte_offset: usize) -> Option<Self> {
        match (row.checked_add(1), column.checked_add(1)) {
            (Some(line), Some(column)) => Some(Self {
                line,
                column,
                byte_offset,
            }),
            _ => None,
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
        let range = Self { start, end };
        range.validate()?;
        Ok(range)
    }
}

impl Span {
    /// Check source coordinates before accepting a native or stored occurrence.
    ///
    /// # Errors
    /// Returns an error if the byte offsets cannot fit the given lines and columns.
    pub fn validate(self) -> Result<(), &'static str> {
        self.start.checked_after(Position::ORIGIN)?;
        self.end.checked_after(self.start)?;
        Ok(())
    }

    /// Borrow the original text, rejecting invalid offsets and split UTF-8 characters.
    #[must_use]
    pub fn text(self, source: &str) -> Option<&str> {
        source.get(self.start.byte_offset..self.end.byte_offset)
    }
}
