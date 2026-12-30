use super::*;
use clarisworks::Encoding;

fn strings(args: &[&str]) -> Vec<String> {
    args.iter().map(|s| (*s).to_string()).collect()
}

#[test]
fn parses_a_command_with_an_encoding() {
    let command = parse(&strings(&["text", "--encoding", "sjis", "a.cwk"])).unwrap();
    assert_eq!(command.action, Action::Text);
    assert_eq!(command.encoding, EncodingChoice::Fixed(Encoding::ShiftJis));
    assert_eq!(command.path, "a.cwk");
}

#[test]
fn detects_the_encoding_unless_one_is_given() {
    let default = parse(&strings(&["text", "a.cwk"])).unwrap();
    assert_eq!(default.encoding, EncodingChoice::Auto);
    let auto = parse(&strings(&["text", "--encoding", "auto", "a.cwk"])).unwrap();
    assert_eq!(auto.encoding, EncodingChoice::Auto);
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
        (".", ImageFormat::Auto, true)
    );
    let png = parse(&strings(&["images", "--format", "png", "a.cwk"])).unwrap();
    assert_eq!(png.image_format, ImageFormat::Png);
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
fn parses_the_table_command_with_and_without_an_output_directory() {
    let to_stdout = parse(&strings(&["table", "--encoding", "win", "a.cwk"])).unwrap();
    assert_eq!(to_stdout.action, Action::Table);
    assert_eq!(to_stdout.encoding, EncodingChoice::Fixed(Encoding::Windows1252));
    assert!(!to_stdout.out_dir_given);
    let to_dir = parse(&strings(&["table", "--out", "csv", "a.cwk"])).unwrap();
    assert_eq!((to_dir.out_dir.as_str(), to_dir.out_dir_given), ("csv", true));
}

#[test]
fn parses_pdf_with_an_optional_output_file() {
    let defaults = parse(&strings(&["pdf", "a.cwk"])).unwrap();
    assert_eq!((defaults.action, defaults.out_file), (Action::Pdf, None));
    let custom = parse(&strings(&["pdf", "--out", "x.pdf", "--encoding", "win", "a.cwk"])).unwrap();
    assert_eq!(custom.out_file.as_deref(), Some("x.pdf"));
    assert_eq!(custom.encoding, EncodingChoice::Fixed(Encoding::Windows1252));
}

#[test]
fn parses_html_with_an_optional_output_file() {
    let defaults = parse(&strings(&["html", "a.cwk"])).unwrap();
    assert_eq!((defaults.action, defaults.out_file), (Action::Html, None));
    let custom = parse(&strings(&["html", "--out", "x.html", "a.cwk"])).unwrap();
    assert_eq!(custom.out_file.as_deref(), Some("x.html"));
}

#[test]
fn parses_markdown_options() {
    let command = parse(&strings(&[
        "md",
        "--out",
        "out/",
        "--images",
        "pics",
        "--no-heading-guess",
        "--front-matter",
        "a.cwk",
    ]))
    .unwrap();
    assert_eq!(command.action, Action::Markdown);
    assert_eq!(command.out_file.as_deref(), Some("out/"));
    assert_eq!(command.md.images.as_deref(), Some("pics"));
    assert!(command.md.no_heading_guess && command.md.front_matter && !command.md.embed);
    assert_eq!(
        parse(&strings(&["markdown", "a.cwk"])).unwrap().action,
        Action::Markdown
    );
    assert!(parse(&strings(&["md", "--images"])).is_err());
}

#[test]
fn slide_notes_is_off_unless_asked() {
    assert!(!parse(&strings(&["pdf", "a.cwk"])).unwrap().slide_notes);
    assert!(
        parse(&strings(&["pdf", "--slide-notes", "a.cwk"]))
            .unwrap()
            .slide_notes
    );
    assert!(
        parse(&strings(&["svg", "a.cwk", "--slide-notes"]))
            .unwrap()
            .slide_notes
    );
}
