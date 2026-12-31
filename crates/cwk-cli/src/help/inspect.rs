//! Help for the commands that look inside a document: `info`, `text`, `json`.

use super::{CommandHelp, ENCODING, FILE};

pub const INFO: CommandHelp = CommandHelp {
    name: "info",
    aliases: &[],
    summary: "Show what a document holds: kind, version, page, fonts, pictures",
    about: "Prints a report of the parsed document: its kind and AppleWorks generation, the\n\
versions that saved and created it (with the platform, Mac or Windows) and its PRONOM\n\
format id, the text frames, spreadsheets and databases, page size and margins, fonts,\n\
styles, document summary, and every picture, bitmap and EPS with its size. A ClarisWorks 5\n\
clip-art library also lists its entries in palette order: name, kind and size.",
    usage: "info <file>",
    arguments: &[FILE],
    options: &[],
    output: "The report on standard output; nothing is written to disk.",
    examples: &[
        ("cwk info letter.cwk", "Kind, version, pages, fonts, pictures"),
        ("cwk info letter.cwk | grep '^kind'", "Just the document kind"),
        (
            "cwk info old.cwk | grep '^created by'",
            "Which version and platform made it",
        ),
    ],
};

pub const TEXT: CommandHelp = CommandHelp {
    name: "text",
    aliases: &[],
    summary: "Print the plain text in reading order",
    about: "Prints the document's text in reading order, without formatting.\n\
Date and time fields are left empty. A clip-art library: each entry's name, then the\n\
text of its text boxes.",
    usage: "text [--encoding NAME] <file>",
    arguments: &[FILE],
    options: &[ENCODING],
    output: "UTF-8 text on standard output.",
    examples: &[
        ("cwk text letter.cwk", "The text, encoding detected"),
        (
            "cwk text --encoding shift-jis memo.cwk",
            "Force Japanese (Shift-JIS)",
        ),
        ("cwk text letter.cwk > letter.txt", "Save it to a file"),
    ],
};

pub const JSON: CommandHelp = CommandHelp {
    name: "json",
    aliases: &[],
    summary: "Print the parsed document model as JSON",
    about: "Prints everything the parser read (header, text frames with style runs, tables,\n\
graphics, pictures, page setup, styles) as pretty-printed JSON. The shape is described\n\
in docs/HOW-IT-WORKS.md; it is the same JSON the WebAssembly parseToJson returns.",
    usage: "json <file>",
    arguments: &[FILE],
    options: &[],
    output: "JSON on standard output.",
    examples: &[
        ("cwk json letter.cwk > letter.json", "Save the model"),
        ("cwk json letter.cwk | jq .header", "Kind and generation only"),
    ],
};
