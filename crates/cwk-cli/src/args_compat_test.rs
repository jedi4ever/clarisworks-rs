//! Invocations scripts and tools already use (tools/visual, tools/survey, tests) must keep
//! parsing to the same command (ADR 0033).

use super::*;
use clarisworks::Encoding;

fn parsed(args: &[&str]) -> Command {
    let strings: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();
    parse(&strings).unwrap()
}

#[test]
fn tool_invocations_parse_as_before() {
    let info = parsed(&["info", "f.cwk"]);
    assert_eq!((info.action, info.path.as_str()), (Action::Info, "f.cwk"));
    assert_eq!(parsed(&["json", "f.cwk"]).action, Action::Json);
    let text = parsed(&["text", "--encoding", "mac-roman", "f.cwk"]);
    assert_eq!(text.encoding, EncodingChoice::Fixed(Encoding::MacRoman));
    let pdf = parsed(&["pdf", "--out", "w/1.pdf", "f.cwk"]);
    assert_eq!(pdf.out_file.as_deref(), Some("w/1.pdf"));
    let images = parsed(&["images", "--out", "scratch", "f.cwk"]);
    assert_eq!((images.out_dir.as_str(), images.out_dir_given), ("scratch", true));
}

#[test]
fn options_after_the_file_still_count() {
    let pdf = parsed(&["pdf", "f.cwk", "--out", "x.pdf", "--encoding", "win"]);
    assert_eq!(pdf.path, "f.cwk");
    assert_eq!(pdf.out_file.as_deref(), Some("x.pdf"));
    assert_eq!(pdf.encoding, EncodingChoice::Fixed(Encoding::Windows1252));
}

#[test]
fn options_of_other_commands_are_still_accepted() {
    // The parser has always shared one option set; scripts may rely on it.
    let text = parsed(&["text", "--out", "x", "--no-preview", "f.cwk"]);
    assert_eq!((text.action, text.out_file.as_deref()), (Action::Text, Some("x")));
    assert!(!text.include_preview);
    let svg = parsed(&["svg", "--embed", "f.cwk"]);
    assert!(svg.md.embed);
}

#[test]
fn defaults_are_unchanged() {
    let command = parsed(&["md", "f.cwk"]);
    assert_eq!(command.encoding, EncodingChoice::Auto);
    assert_eq!((command.out_dir.as_str(), command.out_dir_given), (".", false));
    assert_eq!(
        (command.image_format, command.include_preview),
        (ImageFormat::Auto, true)
    );
    assert_eq!(command.out_file, None);
    assert_eq!(command.md, crate::md_args::MdFlags::default());
}

#[test]
fn errors_name_the_problem_without_the_usage() {
    let strings = |args: &[&str]| args.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
    assert_eq!(parse(&strings(&["pdf"])), Err("missing <file>".into()));
    assert_eq!(
        parse(&strings(&["pdf", "--bogus", "a"])),
        Err("unknown option '--bogus'".into())
    );
    assert_eq!(
        parse(&strings(&["info", "a", "b"])),
        Err("unexpected argument 'b'".into())
    );
}
