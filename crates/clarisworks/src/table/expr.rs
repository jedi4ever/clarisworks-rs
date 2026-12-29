//! The decoded formula model: cell references, operators and expressions
//! (parsed in `formula.rs`; token meanings: `docs/format/tables.md#formulas`).

use serde::Serialize;

/// A cell reference, resolved to absolute zero-based indices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CellRef {
    /// Zero-based row.
    pub row: u32,
    /// Zero-based column.
    pub column: u32,
    /// Stored as a displacement from the formula's own cell (shown without `$`).
    pub row_relative: bool,
    /// Stored as a displacement from the formula's own cell (shown without `$`).
    pub column_relative: bool,
}

/// Binary operators, by token value 0x00–0x0b.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum BinaryOp {
    /// `<`
    Less,
    /// `>`
    Greater,
    /// `=`
    Equal,
    /// `<=`
    LessOrEqual,
    /// `>=`
    GreaterOrEqual,
    /// `<>`
    NotEqual,
    /// `&` (text concatenation)
    Concatenate,
    /// `+`
    Add,
    /// `-`
    Subtract,
    /// `*`
    Multiply,
    /// `/`
    Divide,
    /// `^`
    Power,
}

/// Unary operators: 0x0c percent (postfix), 0x0d negation, 0x0e parentheses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum UnaryOp {
    /// Postfix `%`.
    Percent,
    /// Prefix `-`.
    Negate,
    /// Parentheses.
    Group,
}

/// A decoded formula expression.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Expr {
    /// An integer literal.
    Integer(i32),
    /// A number literal.
    Number(f64),
    /// A text literal (document encoding).
    Text(Vec<u8>),
    /// A cell reference.
    Cell(CellRef),
    /// A cell range, first to last.
    Range(CellRef, CellRef),
    /// A database field, by field index.
    Field(u8),
    /// A unary operator applied to an expression.
    Unary(UnaryOp, Box<Expr>),
    /// A binary operator applied to two expressions.
    Binary(BinaryOp, Box<Expr>, Box<Expr>),
    /// A function call by function id (see `function_name`).
    Function {
        /// The function id.
        id: u8,
        /// The arguments.
        args: Vec<Expr>,
    },
}
