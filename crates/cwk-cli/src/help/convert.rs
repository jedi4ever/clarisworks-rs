//! Help for the commands that render a document: `pdf`, `html`, `md`, `svg`.

use super::{CommandHelp, ENCODING, FILE, SLIDE_NOTES};

pub const PDF: CommandHelp = CommandHelp {
    name: "pdf",
    aliases: &[],
    summary: "Render the pages to PDF",
    about: "Lays the pages out with the document's page size, margins, fonts (bundled Liberation\n\
fonts), columns, text wrap, pictures and shapes, breaking pages where AppleWorks did.\n\
No external programs are needed. A clip-art library becomes a contact sheet: every entry\n\
at its own size with its name under it.",
    usage: "pdf [--out FILE] [--encoding NAME] [--slide-notes] <file>",
    arguments: &[FILE],
    options: &[
        (
            "--out FILE",
            "Write the PDF to FILE (default: <stem>.pdf in the current folder)",
        ),
        ENCODING,
        SLIDE_NOTES,
    ],
    output: "<stem>.pdf (the file name without its extension), or --out FILE; prints\n\
'wrote FILE (N pages, B bytes)' and any warnings. Date and time fields show the\n\
conversion time; set CWK_NOW=2026-07-03T09:05 for reproducible output. Characters\n\
outside the bundled fonts (CJK) are drawn as boxes; html and text keep them.",
    examples: &[
        ("cwk pdf letter.cwk", "Write letter.pdf"),
        (
            "cwk pdf --out pdf/letter.pdf letter.cwk",
            "Choose the output file",
        ),
        ("CWK_NOW=2026-01-01 cwk pdf letter.cwk", "Fixed date fields"),
    ],
};

pub const HTML: CommandHelp = CommandHelp {
    name: "html",
    aliases: &[],
    summary: "Render the pages to one self-contained HTML file",
    about: "The same page layout as pdf, as one HTML file with real, selectable text, pictures\n\
embedded at full resolution and no scripts. It uses the browser's fonts.",
    usage: "html [--out FILE] [--encoding NAME] [--slide-notes] <file>",
    arguments: &[FILE],
    options: &[
        (
            "--out FILE",
            "Write the HTML to FILE (default: <stem>.html in the current folder)",
        ),
        ENCODING,
        SLIDE_NOTES,
    ],
    output: "<stem>.html, or --out FILE; prints 'wrote FILE'. Date and time fields show\n\
the conversion time (CWK_NOW fixes it, as for pdf).",
    examples: &[
        ("cwk html letter.cwk", "Write letter.html"),
        (
            "cwk html --out site/letter.html letter.cwk",
            "Choose the output file",
        ),
    ],
};

pub const MD: CommandHelp = CommandHelp {
    name: "md",
    aliases: &["markdown"],
    summary: "Convert to Markdown (CommonMark + GFM) in reading order",
    about: "Writes headings, emphasis, lists, footnotes, tables, links and pictures in reading\n\
order. Pictures are written as files and linked, embedded as data: URIs, or left as\n\
placeholders. A clip-art library is a gallery: a heading per entry, its picture (an SVG\n\
file) and its text. Spec: docs/specs/markdown.md.",
    usage: "md [--out FILE|DIR] [--images DIR|--no-images|--embed] [options] <file>",
    arguments: &[FILE],
    options: &[
        (
            "--out FILE|DIR",
            "Write to FILE, or to DIR/<stem>.md with the pictures next to it\n\
(DIR: an existing folder, a path ending in '/' or without an\nextension; default: standard output)",
        ),
        ("--images DIR", "Write the pictures to DIR and link them"),
        ("--no-images", "Placeholders only, no picture files"),
        ("--embed", "Pictures inline as data: URIs (one file, larger)"),
        ("--html-inline", "Underline as <u> (plain Markdown has none)"),
        (
            "--no-heading-guess",
            "Headings from named styles only, not from big bold lines",
        ),
        ("--headers", "Include header and footer text"),
        ("--front-matter", "Start with YAML front matter (title, source)"),
        ENCODING,
    ],
    output: "Markdown on standard output, or the file 'wrote FILE (B bytes)'. Pictures are\n\
named as by 'cwk images' (<stem>-picture-<n>.png, ...); with neither --out DIR,\n\
--images nor --embed they are placeholders.",
    examples: &[
        ("cwk md letter.cwk > letter.md", "Text only, picture placeholders"),
        (
            "cwk md --out export/ letter.cwk",
            "export/letter.md and its pictures",
        ),
        (
            "cwk md --embed --out letter.md letter.cwk",
            "One file, pictures inside",
        ),
        (
            "cwk md --front-matter --headers letter.cwk",
            "With metadata and headers",
        ),
    ],
};

pub const SVG: CommandHelp = CommandHelp {
    name: "svg",
    aliases: &[],
    summary: "Write one SVG per page",
    about: "Draws each page as an SVG file: the same laid-out pages as pdf and html (text,\n\
tables, shapes, pictures), text as real <text> spread to the PDF's widths. Date and time\n\
fields show the conversion time (CWK_NOW).",
    usage: "svg [--out DIR] [--encoding NAME] [--slide-notes] <file>",
    arguments: &[FILE],
    options: &[
        (
            "--out DIR",
            "Folder for the pages, created if needed (default: current folder)",
        ),
        ENCODING,
        SLIDE_NOTES,
    ],
    output: "DIR/<stem>-page-<n>.svg for every page; prints 'wrote FILE' per page.",
    examples: &[
        ("cwk svg drawing.cwk", "drawing-page-1.svg, ... here"),
        ("cwk svg --out pages drawing.cwk", "Into the folder pages/"),
    ],
};

/// The "Convert" group of `cwk help`: these and the Word and Excel exports.
pub const GROUP: &[&CommandHelp] = &[&PDF, &HTML, &MD, &SVG, &super::office::DOCX, &super::office::XLSX];
