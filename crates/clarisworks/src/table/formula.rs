//! Formula tokens: a prefix (Polish) expression, operator first.
//! Token meanings: `docs/format/tables.md#formulas`.

use crate::byte_reader::ByteReader;
use crate::table::extended::{extended_to_f64, EXTENDED_LEN};

pub use super::expr::{BinaryOp, CellRef, Expr, UnaryOp};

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

#[cfg(test)]
mod tests {
    use super::{parse_formula, CellRef, Expr, FormulaContext};

    const AT_B2: FormulaContext = FormulaContext {
        row: 1,
        column: 1,
        wide_references: false,
    };

    #[test]
    fn reads_long_and_byte_integers() {
        assert_eq!(
            parse_formula(&[0x11, 0, 1, 0, 0], AT_B2),
            Some(Expr::Integer(65_536))
        );
        assert_eq!(parse_formula(&[0x18, 0xff, 0x1f], AT_B2), Some(Expr::Integer(-1)));
    }

    #[test]
    fn appleworks_6_references_carry_two_more_bytes() {
        let wide = FormulaContext {
            wide_references: true,
            ..AT_B2
        };
        let a1 = Expr::Cell(CellRef {
            row: 0,
            column: 0,
            row_relative: false,
            column_relative: false,
        });
        assert_eq!(parse_formula(&[0x13, 0, 0, 0, 0, 9, 9], wide), Some(a1.clone()));
        assert_eq!(
            parse_formula(&[0x13, 0, 0, 0, 0, 9, 9], AT_B2),
            None,
            "two bytes left over"
        );
        assert_eq!(parse_formula(&[0x13, 0, 0, 0, 0], AT_B2), Some(a1));
    }

    #[test]
    fn refuses_bad_arguments_and_nesting_past_the_depth_limit() {
        // A function of two arguments whose second is an unknown token.
        assert_eq!(parse_formula(&[0x16, 0x49, 2, 0x18, 1, 0xee], AT_B2), None);
        // 64 nested negations.
        let mut deep = vec![0x0d; 64];
        deep.extend_from_slice(&[0x18, 1]);
        assert_eq!(parse_formula(&deep, AT_B2), None);
        assert!(parse_formula(&deep[1..], AT_B2).is_some(), "63 levels are fine");
    }
}
