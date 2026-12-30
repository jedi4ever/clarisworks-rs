use super::*;

fn v6_run(face: u16, line_face: u16) -> Vec<u8> {
    let mut entry = vec![0, 0, 0, 0, 0, 1];
    entry.extend(face.to_be_bytes());
    entry.extend([12, 0, 0, 0]);
    entry.extend(line_face.to_be_bytes());
    entry.extend([0; 4]);
    entry
}

#[test]
fn reads_the_second_face_word_of_appleworks_6_runs() {
    let runs = parse_runs(&v6_run(0, 0x22), Generation::AppleWorks6).expect("one run");
    assert_eq!(runs[0].line_face, 0x22);
    assert!(runs[0].double_underline() && runs[0].underline() && runs[0].strike_through());
    let plain = parse_runs(&v6_run(0x60, 0), Generation::AppleWorks6).expect("one run");
    assert!(!plain[0].underline() && !plain[0].strike_through());
    assert!(plain[0].face.condensed() && plain[0].face.extended());
}

#[test]
fn face_bit_0x2000_is_a_double_underline() {
    let runs = parse_runs(&v6_run(0x2000, 0), Generation::AppleWorks6).expect("one run");
    assert!(runs[0].double_underline() && runs[0].underline());
}

#[test]
fn earlier_generations_have_no_second_face_word() {
    let entry = [0, 0, 0, 0, 0, 1, 0, 4, 12, 0, 0xff, 0xff];
    let runs = parse_runs(&entry, Generation::ClarisWorks5).expect("one run");
    assert_eq!(runs[0].line_face, 0);
    assert!(runs[0].underline() && !runs[0].double_underline());
}

#[test]
fn keeps_the_style_reference_of_generation_4_to_6_runs() {
    let entry = [0, 0, 0, 0, 0, 1, 0, 4, 12, 0, 0, 7];
    let runs = parse_runs(&entry, Generation::ClarisWorks5).expect("one run");
    assert_eq!(runs[0].style, Some(7));
    let none = [0, 0, 0, 0, 0, 1, 0, 4, 12, 0, 0xff, 0xff];
    assert_eq!(
        parse_runs(&none, Generation::ClarisWorks5).expect("one run")[0].style,
        None
    );
    assert_eq!(
        parse_runs(&v6_run(0, 0), Generation::AppleWorks6).expect("run")[0].style,
        Some(0)
    );
    let v1 = [0, 0, 0, 0, 0, 1, 0, 4, 12, 0];
    assert_eq!(
        parse_runs(&v1, Generation::ClarisWorks1).expect("one run")[0].style,
        None
    );
}
