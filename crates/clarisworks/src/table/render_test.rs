use super::{csv_line, csv_value, time_of_day, CellValue, Encoding};

#[test]
fn booleans_and_formulas_without_a_saved_result() {
    assert_eq!(csv_value(&CellValue::Boolean(true), Encoding::MacRoman), "TRUE");
    let formula = CellValue::Formula {
        tokens: vec![],
        expr: None,
        text: Some("=A1+1".into()),
        cached: None,
    };
    assert_eq!(csv_value(&formula, Encoding::MacRoman), "=A1+1");
}

#[test]
fn writes_the_time_of_day() {
    assert_eq!(time_of_day(0.6875), "16:30:00");
    assert_eq!(time_of_day(2247.0), "00:00:00");
    assert_eq!(time_of_day(0.071_527_777_8), "01:43:00");
}

#[test]
fn quotes_only_when_needed() {
    let fields = ["a".to_string(), "b,c".into(), "say \"hi\"".into(), String::new()];
    assert_eq!(csv_line(&fields), "a,\"b,c\",\"say \"\"hi\"\"\",\n");
}
