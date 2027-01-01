//! Help for the Word and Excel exports: `docx`, `xlsx` (ADR 0078).

use super::{CommandHelp, ENCODING, FILE};

pub const DOCX: CommandHelp = CommandHelp {
    name: "docx",
    aliases: &[],
    summary: "Convert to a Word document (.docx)",
    about: "Word processing keeps its paragraphs, rulers (indents, tabs, line spacing), styles,\n\
page setup, columns, header, footer and footnotes, with frames, pictures and shapes at\n\
their page positions. Drawings, presentations, spreadsheets and libraries become one\n\
page each, their text in text boxes and their cells in tables; a database is a table\n\
of its records. Opens in Word, LibreOffice, OnlyOffice and Pages.",
    usage: "docx [--out FILE] [--encoding NAME] <file>",
    arguments: &[FILE],
    options: &[
        (
            "--out FILE",
            "Write the DOCX to FILE (default: <stem>.docx in the current folder)",
        ),
        ENCODING,
    ],
    output: "<stem>.docx, or --out FILE; prints 'wrote FILE (B bytes)'. Date fields and the\n\
document's creation time show the conversion time (CWK_NOW fixes it, as for pdf).",
    examples: &[
        ("cwk docx letter.cwk", "Write letter.docx"),
        ("CWK_NOW=2026-01-01 cwk docx letter.cwk", "Reproducible output"),
    ],
};

pub const XLSX: CommandHelp = CommandHelp {
    name: "xlsx",
    aliases: &[],
    summary: "Convert spreadsheets and databases to an Excel workbook (.xlsx)",
    about: "One sheet per spreadsheet and database: numbers, text, dates and times, logical\n\
values and errors as typed cells with their number formats, fonts, alignment, borders,\n\
fills, column widths and row heights; database field names as the first row. Formulas\n\
Excel understands stay formulas, the others keep their saved results.",
    usage: "xlsx [--out FILE] [--encoding NAME] <file>",
    arguments: &[FILE],
    options: &[
        (
            "--out FILE",
            "Write the XLSX to FILE (default: <stem>.xlsx in the current folder)",
        ),
        ENCODING,
    ],
    output: "<stem>.xlsx, or --out FILE; prints 'wrote FILE (N sheets, C cells, B bytes)' and\n\
how many formulas were kept as formulas. Fails (exit 1) for a document without\n\
spreadsheets or databases.",
    examples: &[
        ("cwk xlsx budget.cws", "Write budget.xlsx"),
        (
            "cwk xlsx --out export/addresses.xlsx addresses.cwk",
            "A database as a workbook",
        ),
    ],
};
