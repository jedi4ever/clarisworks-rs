//! Writes a decoded formula the way ClarisWorks shows it: `=A1+B2`,
//! `=SUM(A1..A5)`, `=$B$3*2`.

use crate::table::formula::{BinaryOp, CellRef, Expr, UnaryOp};
use crate::table::function_names::function_name;
use crate::Encoding;
use std::fmt::Write;

/// The formula text with a leading `=`. Database fields are written with
/// `field_name` (index to display name); text literals use `encoding`.
pub fn formula_text(expr: &Expr, encoding: Encoding, field_name: &dyn Fn(u8) -> String) -> String {
    let mut out = String::from("=");
    write_expr(&mut out, expr, encoding, field_name);
    out
}

fn write_expr(out: &mut String, expr: &Expr, encoding: Encoding, field_name: &dyn Fn(u8) -> String) {
    match expr {
        Expr::Integer(value) => out.push_str(&value.to_string()),
        Expr::Number(value) => out.push_str(&value.to_string()),
        Expr::Text(bytes) => {
            out.push('"');
            out.push_str(&encoding.decode(bytes));
            out.push('"');
        }
        Expr::Cell(cell) => write_cell(out, cell),
        Expr::Range(from, to) => {
            write_cell(out, from);
            out.push_str("..");
            write_cell(out, to);
        }
        Expr::Field(index) => out.push_str(&field_name(*index)),
        Expr::Unary(op, operand) => match op {
            UnaryOp::Percent => {
                write_expr(out, operand, encoding, field_name);
                out.push('%');
            }
            UnaryOp::Negate => {
                out.push('-');
                write_expr(out, operand, encoding, field_name);
            }
            UnaryOp::Group => {
                out.push('(');
                write_expr(out, operand, encoding, field_name);
                out.push(')');
            }
        },
        Expr::Binary(op, left, right) => {
            write_expr(out, left, encoding, field_name);
            out.push_str(operator(*op));
            write_expr(out, right, encoding, field_name);
        }
        Expr::Function { id, args } => {
            match function_name(*id) {
                Some(name) => out.push_str(name),
                None => {
                    let _ = write!(out, "FUNCTION_{id:02X}");
                }
            }
            out.push('(');
            for (index, arg) in args.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_expr(out, arg, encoding, field_name);
            }
            out.push(')');
        }
    }
}

fn operator(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::Less => "<",
        BinaryOp::Greater => ">",
        BinaryOp::Equal => "=",
        BinaryOp::LessOrEqual => "<=",
        BinaryOp::GreaterOrEqual => ">=",
        BinaryOp::NotEqual => "<>",
        BinaryOp::Concatenate => "&",
        BinaryOp::Add => "+",
        BinaryOp::Subtract => "-",
        BinaryOp::Multiply => "*",
        BinaryOp::Divide => "/",
        BinaryOp::Power => "^",
    }
}

/// `A1` style name; `$` marks an absolute row or column.
fn write_cell(out: &mut String, cell: &CellRef) {
    if !cell.column_relative {
        out.push('$');
    }
    out.push_str(&column_name(cell.column));
    if !cell.row_relative {
        out.push('$');
    }
    out.push_str(&(u64::from(cell.row) + 1).to_string());
}

/// Column letters: 0 is `A`, 25 `Z`, 26 `AA`.
#[must_use]
pub fn column_name(column: u32) -> String {
    let mut letters = Vec::new();
    let mut rest = u64::from(column) + 1;
    while rest > 0 {
        let digit = u8::try_from((rest - 1) % 26).unwrap_or(0);
        letters.push(char::from(b'A' + digit));
        rest = (rest - 1) / 26;
    }
    letters.iter().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::{column_name, formula_text};
    use crate::table::formula::{parse_formula, FormulaContext};
    use crate::Encoding;

    fn text(tokens: &[u8], row: u32, column: u32) -> Option<String> {
        let context = FormulaContext {
            row,
            column,
            wide_references: false,
        };
        let expr = parse_formula(tokens, context)?;
        Some(formula_text(&expr, Encoding::MacRoman, &|i| format!("'f{i}'")))
    }

    #[test]
    fn writes_operators_references_and_functions() {
        // IF(L4=0,0,$D$22*$D$24) from cell I6 (row 5, column 8).
        let tokens = [
            0x16, 0x1c, 3, 0x02, 0x13, 0xff, 0xff, 0x80, 0x03, 0x10, 0, 0, 0x10, 0, 0, 0x09, 0x13, 0, 0x15,
            0, 3, 0x13, 0, 0x17, 0, 3, 0x1f,
        ];
        assert_eq!(text(&tokens, 5, 8).as_deref(), Some("=IF(L5=0,0,$D$22*$D$24)"));
        let sum = [0x16, 0x49, 1, 0x14, 0, 0, 0, 0, 0, 4, 0, 0];
        assert_eq!(text(&sum, 9, 9).as_deref(), Some("=SUM($A$1..$A$5)"));
        let neg = [0x0e, 0x0d, 0x0c, 0x19, 2];
        assert_eq!(text(&neg, 0, 0).as_deref(), Some("=(-'f2'%)"));
        // A function id with no known name keeps its number.
        assert_eq!(text(&[0x16, 0xfe, 0], 0, 0).as_deref(), Some("=FUNCTION_FE()"));
    }

    #[test]
    fn rejects_unknown_tokens_early_end_markers_and_bad_references() {
        assert_eq!(text(&[0x1f, 0x10, 0, 1], 0, 0), None);
        assert_eq!(text(&[0x10, 0, 1, 0x1f, 0x1f], 0, 0), None);
        assert_eq!(text(&[0x17], 0, 0), None);
        assert_eq!(text(&[0x13, 0xff, 0xff, 0, 0], 0, 0), None);
        assert_eq!(text(&[0x07, 0x10, 0, 1], 0, 0), None);
    }

    #[test]
    fn names_columns_past_z() {
        assert_eq!(column_name(0), "A");
        assert_eq!(column_name(25), "Z");
        assert_eq!(column_name(26), "AA");
        assert_eq!(column_name(255), "IV");
    }
}
