//! Spreadsheet and database function ids (token 0x16) and their names as
//! ClarisWorks displays them. The id order is from libmwaw
//! `ClarisWksDbaseContent::readFormula`; the spelling is ClarisWorks'.

const NAMES: [&str; 0x64] = [
    // 0x00
    "ABS",
    "ACOS",
    "ALERT",
    "AND",
    "CODE",
    "ASIN",
    "ATAN",
    "ATAN2", //
    "AVERAGE",
    "CHOOSE",
    "CHAR",
    "CONCAT",
    "COS",
    "COUNT",
    "DATE",
    "DATETOTEXT", //
    // 0x10
    "TEXTTODATE",
    "DAY",
    "DAYNAME",
    "DAYOFYEAR",
    "DEGREES",
    "ERROR",
    "EXACT",
    "EXP", //
    "FRAC",
    "FV",
    "HLOOKUP",
    "HOUR",
    "IF",
    "INDEX",
    "INT",
    "IRR", //
    // 0x20
    "ISBLANK",
    "ISERROR",
    "ISNA",
    "ISNUMBER",
    "ISTEXT",
    "LEFT",
    "LN",
    "LOG", //
    "LOG10",
    "LOOKUP",
    "LOWER",
    "MATCH",
    "MAX",
    "MID",
    "MIN",
    "MINUTE", //
    // 0x30
    "MIRR",
    "MOD",
    "MONTHNAME",
    "NA",
    "NOT",
    "NOW",
    "NPER",
    "NPV", //
    "NUMTOTEXT",
    "OR",
    "PI",
    "PMT",
    "PRODUCT",
    "PROPER",
    "PV",
    "RADIANS", //
    // 0x40
    "RAND",
    "RATE",
    "REPLACE",
    "RIGHT",
    "ROUND",
    "SECOND",
    "SIGN",
    "SQRT", //
    "STDEV",
    "SUM",
    "TAN",
    "REPT",
    "TEXTTONUM",
    "TIME",
    "TIMETOTEXT",
    "TEXTTOTIME", //
    // 0x50 (0x50 is unknown)
    "",
    "TRIM",
    "TYPE",
    "UPPER",
    "VAR",
    "VLOOKUP",
    "WEEKDAY",
    "WEEKOFYEAR", //
    "YEAR",
    "FIND",
    "COLUMN",
    "ROW",
    "FACT",
    "LEN",
    "SIN",
    "MONTH", //
    // 0x60
    "TRUNC",
    "COUNT2",
    "MACRO",
    "BEEP",
];

/// The function's name, or `None` for an id no source names.
#[must_use]
pub fn function_name(id: u8) -> Option<&'static str> {
    NAMES
        .get(usize::from(id))
        .copied()
        .filter(|name| !name.is_empty())
}

#[cfg(test)]
mod tests {
    use super::function_name;

    #[test]
    fn names_known_ids_only() {
        assert_eq!(function_name(0x1e), Some("INT"));
        assert_eq!(function_name(0x49), Some("SUM"));
        assert_eq!(function_name(0x50), None);
        assert_eq!(function_name(0x70), None);
    }
}
