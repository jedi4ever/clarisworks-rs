use super::*;

fn strings(args: &[&str]) -> Vec<String> {
    args.iter().map(|s| (*s).to_string()).collect()
}

#[test]
fn parses_a_command_with_an_encoding() {
    let command = parse(&strings(&["text", "--encoding", "sjis", "a.cwk"])).unwrap();
    assert_eq!(command.action, Action::Text);
    assert_eq!(command.encoding, Encoding::ShiftJis);
    assert_eq!(command.path, "a.cwk");
}

#[test]
fn parses_image_options_with_png_and_previews_by_default() {
    let defaults = parse(&strings(&["images", "a.cwk"])).unwrap();
    assert_eq!(
        (
            defaults.out_dir.as_str(),
            defaults.image_format,
            defaults.include_preview
        ),
        (".", ImageFormat::Png, true)
    );
    let custom = parse(&strings(&[
        "images",
        "--out",
        "pics",
        "--format",
        "pict",
        "--no-preview",
        "a.cwk",
    ]))
    .unwrap();
    assert_eq!(custom.action, Action::Images);
    assert_eq!(
        (
            custom.out_dir.as_str(),
            custom.image_format,
            custom.include_preview
        ),
        ("pics", ImageFormat::Pict, false)
    );
}

#[test]
fn rejects_bad_arguments() {
    assert!(parse(&strings(&["text"])).is_err());
    assert!(parse(&strings(&["print", "a.cwk"])).is_err());
    assert!(parse(&strings(&["info", "a.cwk", "b.cwk"])).is_err());
    assert!(parse(&strings(&["images", "--format", "gif", "a.cwk"])).is_err());
    assert!(parse(&strings(&["images", "--out"])).is_err());
    assert!(parse(&strings(&["images", "--bogus", "a.cwk"])).is_err());
}

#[test]
fn parses_pdf_with_an_optional_output_file() {
    let defaults = parse(&strings(&["pdf", "a.cwk"])).unwrap();
    assert_eq!((defaults.action, defaults.out_file), (Action::Pdf, None));
    let custom = parse(&strings(&["pdf", "--out", "x.pdf", "--encoding", "win", "a.cwk"])).unwrap();
    assert_eq!(custom.out_file.as_deref(), Some("x.pdf"));
    assert_eq!(custom.encoding, Encoding::Windows1252);
}
