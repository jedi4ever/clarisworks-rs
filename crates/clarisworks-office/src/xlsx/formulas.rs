//! ClarisWorks formulas as Excel formulas, from the decoded expression tree: cell references
//! with `$` where absolute, `A1:B2` ranges, the operators, text literals, and the functions
//! Excel has with the same name and arguments (two renamed: CONCAT → CONCATENATE, COUNT2 →
//! COUNTA). A formula with anything else (an AppleWorks-only function, a database field in a
//! spreadsheet) is not translated: the caller writes the saved result instead.

use clarisworks::{column_name, function_name, BinaryOp, CellRef, Encoding, Expr, UnaryOp};

/// ClarisWorks functions Excel has with the same meaning, under the same name.
const SAME: &[&str] = &[
    "ABS", "ACOS", "AND", "ASIN", "ATAN", "ATAN2", "AVERAGE", "CHOOSE", "CHAR", "CODE", "COS", "COUNT",
    "DATE", "DAY", "DEGREES", "EXACT", "EXP", "FV", "HLOOKUP", "HOUR", "IF", "INDEX", "INT", "ISBLANK",
    "ISERROR", "ISNA", "ISNUMBER", "ISTEXT", "LEFT", "LN", "LOG10", "LOOKUP", "LOWER", "MATCH", "MAX", "MID",
    "MIN", "MINUTE", "MOD", "NA", "NOT", "NOW", "NPER", "NPV", "OR", "PI", "PMT", "PRODUCT", "PROPER", "PV",
    "RADIANS", "RAND", "RATE", "REPLACE", "RIGHT", "ROUND", "SECOND", "SIGN", "SQRT", "STDEV", "SUM", "TAN",
    "REPT", "TIME", "TRIM", "UPPER", "VAR", "VLOOKUP", "WEEKDAY", "YEAR", "FIND", "COLUMN", "ROW", "FACT",
    "LEN", "SIN", "MONTH", "TRUNC",
];

/// Why a formula stays a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Untranslated {
    /// Not every token was decoded.
    Undecoded,
    /// A function Excel lacks (its ClarisWorks name, or `#id`).
    Function(String),
    /// A database field reference outside a database record.
    Field,
}

/// Translates expressions; `row` is the 0-based sheet row a database record is written on
/// (its field references become cells of that row).
pub struct Translator {
    /// The text encoding of literals.
    pub encoding: Encoding,
    /// The sheet row of the record, for database formulas.
    pub row: Option<u32>,
}

impl Translator {
    /// `=…` for `expr`, or why it cannot be translated.
    ///
    /// # Errors
    ///
    /// [`Untranslated`] naming the first part Excel cannot take.
    pub fn formula(&self, expr: Option<&Expr>) -> Result<String, Untranslated> {
        let expr = expr.ok_or(Untranslated::Undecoded)?;
        Ok(format!("={}", self.expr(expr)?))
    }

    fn expr(&self, expr: &Expr) -> Result<String, Untranslated> {
        Ok(match expr {
            Expr::Integer(value) => value.to_string(),
            Expr::Number(value) if value.is_finite() => format!("{value}"),
            Expr::Number(_) => return Err(Untranslated::Undecoded),
            Expr::Text(bytes) => format!("\"{}\"", self.encoding.decode(bytes).replace('"', "\"\"")),
            Expr::Cell(cell) => reference(cell),
            Expr::Range(from, to) => format!("{}:{}", reference(from), reference(to)),
            Expr::Field(index) => match self.row {
                Some(row) => format!("{}{}", column_name(u32::from(*index)), row + 1),
                None => return Err(Untranslated::Field),
            },
            Expr::Unary(op, inner) => {
                let inner = self.expr(inner)?;
                match op {
                    UnaryOp::Percent => format!("{inner}%"),
                    UnaryOp::Negate => format!("-{inner}"),
                    UnaryOp::Group => format!("({inner})"),
                }
            }
            Expr::Binary(op, left, right) => {
                format!("{}{}{}", self.expr(left)?, operator(*op), self.expr(right)?)
            }
            Expr::Function { id, args } => {
                let name = excel_function(*id)?;
                let args: Result<Vec<String>, Untranslated> = args.iter().map(|a| self.expr(a)).collect();
                format!("{name}({})", args?.join(","))
            }
        })
    }
}

/// The Excel name of ClarisWorks function `id`.
fn excel_function(id: u8) -> Result<&'static str, Untranslated> {
    match function_name(id) {
        Some("CONCAT") => Ok("CONCATENATE"),
        Some("COUNT2") => Ok("COUNTA"),
        Some(name) if SAME.contains(&name) => Ok(name),
        Some(name) => Err(Untranslated::Function(name.to_string())),
        None => Err(Untranslated::Function(format!("#{id}"))),
    }
}

fn reference(cell: &CellRef) -> String {
    let column = if cell.column_relative { "" } else { "$" };
    let row = if cell.row_relative { "" } else { "$" };
    format!("{column}{}{row}{}", column_name(cell.column), cell.row + 1)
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

#[cfg(test)]
#[path = "formulas_test.rs"]
mod tests;
