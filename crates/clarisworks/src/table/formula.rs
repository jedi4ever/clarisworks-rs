//! Formula tokens: a prefix (Polish) expression, operator first.
//! Token meanings: `docs/format/tables.md#formulas`.

use crate::byte_reader::ByteReader;
use crate::table::extended::{extended_to_f64, EXTENDED_LEN};
use serde::Serialize;

/// A cell reference, resolved to absolute zero-based indices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CellRef {
    pub row: u32,
    pub column: u32,
    /// Stored as a displacement from the formula's own cell (shown without `$`).
    pub row_relative: bool,
    pub column_relative: bool,
}

/// Binary operators, by token value 0x00–0x0b.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum BinaryOp {
    Less,
    Greater,
    Equal,
    LessOrEqual,
    GreaterOrEqual,
    NotEqual,
    Concatenate,
    Add,
    Subtract,
    Multiply,
    Divide,
    Power,
}

/// Unary operators: 0x0c percent (postfix), 0x0d negation, 0x0e parentheses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum UnaryOp {
    Percent,
    Negate,
    Group,
}

/// A decoded formula expression.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Expr {
    Integer(i32),
    Number(f64),
    Text(Vec<u8>),
    Cell(CellRef),
    Range(CellRef, CellRef),
    /// A database field, by field index.
    Field(u8),
    Unary(UnaryOp, Box<Expr>),
    Binary(BinaryOp, Box<Expr>, Box<Expr>),
    /// A function call by function id (see `function_name`).
    Function {
        id: u8,
        args: Vec<Expr>,
    },
}

/// Where the formula lives, needed to resolve relative references.
#[derive(Debug, Clone, Copy)]
pub struct FormulaContext {
    pub row: u32,
    pub column: u32,
    /// AppleWorks 6 stores two more bytes after every cell reference.
    pub wide_references: bool,
}

const END: u8 = 0x1f;
const MAX_DEPTH: usize = 64;

/// Decodes a whole token string; `None` unless every byte is understood.
/// One final end marker (0x1f) is allowed.
pub fn parse_formula(tokens: &[u8], context: FormulaContext) -> Option<Expr> {
    let mut parser = Parser {
        reader: ByteReader::new(tokens),
        at: 0,
        context,
    };
    let expr = parser.expr(0)?;
    if tokens.get(parser.at) == Some(&END) {
        parser.at += 1;
    }
    (parser.at == tokens.len()).then_some(expr)
}

struct Parser<'a> {
    reader: ByteReader<'a>,
    at: usize,
    context: FormulaContext,
}

impl Parser<'_> {
    fn take(&mut self, len: usize) -> Option<&[u8]> {
        let bytes = self.reader.slice(self.at, len)?;
        self.at += len;
        Some(bytes)
    }

    fn byte(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }

    fn word(&mut self) -> Option<u16> {
        let b = self.take(2)?;
        Some(u16::from_be_bytes([b[0], b[1]]))
    }

    fn expr(&mut self, depth: usize) -> Option<Expr> {
        if depth >= MAX_DEPTH {
            return None;
        }
        let token = self.byte()?;
        Some(match token {
            0x00..=0x0b => {
                let left = self.expr(depth + 1)?;
                let right = self.expr(depth + 1)?;
                Expr::Binary(binary_op(token), Box::new(left), Box::new(right))
            }
            0x0c..=0x0e => {
                let op = [UnaryOp::Percent, UnaryOp::Negate, UnaryOp::Group][usize::from(token - 0x0c)];
                Expr::Unary(op, Box::new(self.expr(depth + 1)?))
            }
            0x10 => Expr::Integer(i32::from(i16::from_be_bytes(self.word()?.to_be_bytes()))),
            0x11 => {
                let b = self.take(4)?;
                Expr::Integer(i32::from_be_bytes([b[0], b[1], b[2], b[3]]))
            }
            0x12 => Expr::Number(extended_to_f64(self.take(EXTENDED_LEN)?)?),
            0x13 => Expr::Cell(self.cell_ref()?),
            0x14 => Expr::Range(self.cell_ref()?, self.cell_ref()?),
            0x15 => {
                let len = usize::from(self.byte()?);
                Expr::Text(self.take(len)?.to_vec())
            }
            0x16 => {
                let id = self.byte()?;
                let count = self.byte()?;
                let args = (0..count)
                    .map(|_| self.expr(depth + 1))
                    .collect::<Option<Vec<_>>>()?;
                Expr::Function { id, args }
            }
            0x18 => Expr::Integer(i32::from(i8::from_be_bytes([self.byte()?]))),
            0x19 => Expr::Field(self.byte()?),
            _ => return None,
        })
    }

    /// Row word, then column word: high bit set means a signed 15-bit
    /// displacement from the formula's cell, else an absolute index.
    fn cell_ref(&mut self) -> Option<CellRef> {
        let row_word = self.word()?;
        let column_word = self.word()?;
        if self.context.wide_references {
            self.take(2)?;
        }
        let (row, row_relative) = resolve(row_word, self.context.row)?;
        let (column, column_relative) = resolve(column_word, self.context.column)?;
        Some(CellRef {
            row,
            column,
            row_relative,
            column_relative,
        })
    }
}

fn resolve(word: u16, origin: u32) -> Option<(u32, bool)> {
    if word & 0x8000 == 0 {
        return Some((u32::from(word), false));
    }
    // Sign-extend the low 15 bits.
    let displacement = i64::from(i16::from_be_bytes((word << 1).to_be_bytes()) >> 1);
    let target = i64::from(origin) + displacement;
    Some((u32::try_from(target).ok()?, true))
}

fn binary_op(token: u8) -> BinaryOp {
    use BinaryOp::{
        Add, Concatenate, Divide, Equal, Greater, GreaterOrEqual, Less, LessOrEqual, Multiply, NotEqual,
        Power, Subtract,
    };
    [
        Less,
        Greater,
        Equal,
        LessOrEqual,
        GreaterOrEqual,
        NotEqual,
        Concatenate,
        Add,
        Subtract,
        Multiply,
        Divide,
        Power,
    ][usize::from(token)]
}
