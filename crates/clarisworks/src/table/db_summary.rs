//! Summary field values over a group of records (`Database::summary_value`): the totals a
//! layout's sub-summary and grand summary parts print. Evaluates `SUM`, `COUNT`, `AVERAGE`,
//! `MIN` and `MAX` of one field, numbers, and arithmetic on them; anything else has no
//! value. Layout: `docs/format/database.md`.

use crate::table::expr::{BinaryOp, Expr, UnaryOp};
use crate::table::function_names::function_name;
use crate::table::value::CellValue;
use crate::Database;

impl Database {
    /// The value summary field `field` takes over `records` (indices into `records`);
    /// `None` for other fields and formulas this evaluator does not cover.
    #[must_use]
    pub fn summary_value(&self, field: usize, records: &[usize]) -> Option<f64> {
        let formula = self.fields.get(field)?.formula.as_ref()?;
        self.evaluate(formula, records)
    }

    fn evaluate(&self, expr: &Expr, records: &[usize]) -> Option<f64> {
        match expr {
            Expr::Integer(value) => Some(f64::from(*value)),
            Expr::Number(value) => Some(*value),
            Expr::Unary(UnaryOp::Negate, inner) => Some(-self.evaluate(inner, records)?),
            Expr::Unary(UnaryOp::Group, inner) => self.evaluate(inner, records),
            Expr::Unary(UnaryOp::Percent, inner) => Some(self.evaluate(inner, records)? / 100.0),
            Expr::Binary(op, left, right) => {
                let (a, b) = (self.evaluate(left, records)?, self.evaluate(right, records)?);
                match op {
                    BinaryOp::Add => Some(a + b),
                    BinaryOp::Subtract => Some(a - b),
                    BinaryOp::Multiply => Some(a * b),
                    BinaryOp::Divide => (b != 0.0).then_some(a / b),
                    _ => None,
                }
            }
            Expr::Function { id, args } => {
                let [Expr::Field(field)] = args.as_slice() else {
                    return None;
                };
                let values = self.field_values(usize::from(*field), records);
                aggregate(function_name(*id)?, &values)
            }
            _ => None,
        }
    }

    /// The numbers field `field` holds in `records` (blank and text values left out).
    fn field_values(&self, field: usize, records: &[usize]) -> Vec<Option<f64>> {
        records
            .iter()
            .map(|&record| {
                let value = self.records.get(record)?.get(field)?;
                match value.shown() {
                    CellValue::Blank => None,
                    shown => Some(shown.number().unwrap_or(f64::NAN)),
                }
            })
            .collect()
    }
}

/// `SUM`, `AVERAGE`, `MIN`, `MAX` of the numbers; `COUNT` of the non-blank values.
fn aggregate(name: &str, values: &[Option<f64>]) -> Option<f64> {
    let numbers: Vec<f64> = values.iter().flatten().copied().filter(|v| !v.is_nan()).collect();
    #[allow(clippy::cast_precision_loss)] // record counts are far below 2^52
    let count = |n: usize| n as f64;
    match name {
        "SUM" => Some(numbers.iter().sum()),
        "COUNT" => Some(count(values.iter().flatten().count())),
        "AVERAGE" => (!numbers.is_empty()).then(|| numbers.iter().sum::<f64>() / count(numbers.len())),
        "MIN" => numbers.iter().copied().reduce(f64::min),
        "MAX" => numbers.iter().copied().reduce(f64::max),
        _ => None,
    }
}

#[cfg(test)]
#[path = "db_summary_test.rs"]
mod tests;
