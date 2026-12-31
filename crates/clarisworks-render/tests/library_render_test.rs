//! A clip-art library through the writers (ADR 0073): a contact sheet with each entry's name
//! under it, larger pages for huge entries, one SVG per entry cut to its art, the Markdown
//! gallery, the picture files and the viewer facts.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::model::RenderItem;
use clarisworks_render::{
    build_pages, library_entry_svg, picture_files, render_markdown, render_markdown_with, render_svg,
    viewer_info_json, viewer_summary_json, MarkdownOptions, MediaLinks, MediaMode,
};
use support::library::{library, three_entries, EntrySpec};

fn texts(items: &[RenderItem]) -> Vec<String> {
    items
        .iter()
        .filter_map(|item| match item {
            RenderItem::TextBlock(block) => Some(
                block
                    .lines
                    .iter()
                    .flat_map(|l| l.segments.iter().map(|s| s.text.clone()))
                    .collect::<String>(),
            ),
            _ => None,
        })
        .collect()
}

#[test]
fn the_contact_sheet_shows_every_entry_with_its_name() {
    let doc = parse(&library(&three_entries())).unwrap();
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    assert_eq!(pages.len(), 1);
    assert_eq!((pages[0].size.width, pages[0].size.height), (612.0, 792.0));
    let shown = texts(&pages[0].items);
    for word in ["Box", "Ball", "Caption", "Hello library"] {
        assert!(shown.iter().any(|t| t == word), "{word} missing from {shown:?}");
    }
    let shapes = pages[0]
        .items
        .iter()
        .filter(|i| matches!(i, RenderItem::Shape(_)))
        .count();
    assert_eq!(shapes, 3, "the rectangle, the oval and the text box's frame");
    assert_eq!(render_svg(&doc, Encoding::MacRoman).len(), 1);
}

#[test]
fn an_entry_wider_than_the_printable_area_gets_a_wider_page() {
    let entries = vec![
        EntrySpec::shape(b"Small", 3, [0.0, 0.0, 10.0, 10.0]),
        EntrySpec::shape(b"Map", 3, [0.0, 0.0, 400.0, 700.0]),
    ];
    let pages = build_pages(&parse(&library(&entries)).unwrap(), Encoding::MacRoman).unwrap();
    assert_eq!(pages.len(), 2);
    assert_eq!((pages[1].size.width, pages[1].size.height), (772.0, 792.0));
    assert!(pages.iter().all(|p| p.clip.is_none()));
}

#[test]
fn each_entry_is_an_svg_of_just_its_art() {
    let doc = parse(&library(&three_entries())).unwrap();
    let svg = library_entry_svg(&doc, 0, Encoding::MacRoman).unwrap();
    assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100pt\" height=\"50pt\" viewBox=\"36 36 100 50\">"), "{svg}");
    assert!(!svg.contains(">Box<") && !svg.contains("Hello"), "{svg}");
    assert!(svg.contains("<rect x=\"36\" y=\"36\" width=\"100\" height=\"50\" fill=\"#ffffff\" stroke"));
    let text = library_entry_svg(&doc, 2, Encoding::MacRoman).unwrap();
    assert!(text.contains("Hello"));
    assert!(library_entry_svg(&doc, 3, Encoding::MacRoman).is_none());
    let files: Vec<String> = picture_files(&doc, "lib").into_iter().map(|f| f.name).collect();
    assert_eq!(files, ["lib-entry-1.svg", "lib-entry-2.svg", "lib-entry-3.svg"]);
}

#[test]
fn markdown_is_a_gallery_of_the_entries() {
    let doc = parse(&library(&three_entries())).unwrap();
    assert_eq!(
        render_markdown(&doc, Encoding::MacRoman),
        "Clip-art library, 3 entries.\n\n## Box\n\n\\[entry 1\\]\n\n## Ball\n\n\\[entry 2\\]\n\n\
         ## Caption\n\n\\[entry 3\\]\n\nHello library\n"
    );
    let links = MediaLinks::default().entries(vec![Some("lib-entry-1.svg".into()), None, None]);
    let options = MarkdownOptions::default().media(MediaMode::Links(links));
    let linked = render_markdown_with(&doc, Encoding::MacRoman, &options).text;
    assert!(linked.contains("![Box](lib-entry-1.svg)") && linked.contains("\\[entry 2\\]"));
    let embedded = render_markdown_with(
        &doc,
        Encoding::MacRoman,
        &MarkdownOptions::default().media(MediaMode::Embed),
    );
    assert!(embedded.text.contains("![Ball](data:image/svg+xml;base64,"));
}

#[test]
fn the_viewer_facts_say_it_is_a_library_with_its_entries() {
    let doc = parse(&library(&three_entries())).unwrap();
    assert!(viewer_summary_json(&doc).contains("\"library\":true"));
    assert!(viewer_info_json(&doc, Encoding::MacRoman, 1).contains("\"entries\":3"));
    let plain = parse(&support::header(5, 1, 600)).unwrap();
    assert!(!viewer_summary_json(&plain).contains("library"));
    assert!(viewer_info_json(&plain, Encoding::MacRoman, 1).contains("\"entries\":null"));
}

#[test]
fn a_one_entry_library_without_names_gets_numbered_headings() {
    use clarisworks_render::{library_entry_files, FrontMatter};
    let doc = parse(&support::library::library_with_names(
        &[EntrySpec::shape(b"", 3, [0.0, 0.0, 20.0, 20.0])],
        &[b""],
    ))
    .unwrap();
    let options = MarkdownOptions::default().front_matter(FrontMatter::new("clip"));
    let markdown = render_markdown_with(&doc, Encoding::MacRoman, &options).text;
    assert!(markdown.starts_with("---\n"), "{markdown}");
    assert!(
        markdown.contains("Clip-art library, 1 entry.\n\n## entry 1\n\n\\[entry 1\\]"),
        "{markdown}"
    );
    // A document has no entries to draw or write.
    let plain = parse(&support::header(5, 1, 600)).unwrap();
    assert!(library_entry_svg(&plain, 0, Encoding::MacRoman).is_none());
    assert_eq!(library_entry_files(&plain, "doc", Encoding::MacRoman).len(), 0);
}
