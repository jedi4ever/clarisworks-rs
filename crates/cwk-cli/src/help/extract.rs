//! Help for the commands that pull parts out of a document: `images`, `table`.

use super::{CommandHelp, ENCODING, FILE};

pub const IMAGES: CommandHelp = CommandHelp {
    name: "images",
    aliases: &[],
    summary: "Save every picture, painting and EPS at full resolution",
    about: "Writes each picture in the document as a file: QuickDraw pictures as PNG, stored\n\
JPEGs as .jpg, paintings as PNG, EPS copied as is, and the thumbnail AppleWorks saved.\n\
Pictures that cannot be decoded are kept in their original form with a note. A clip-art\n\
library also writes each entry as <stem>-entry-N.svg, cut to its art.",
    usage: "images [--out DIR] [--format png|pict] [--no-preview] <file>",
    arguments: &[FILE],
    options: &[
        (
            "--out DIR",
            "Folder for the files, created if needed (default: current folder)",
        ),
        (
            "--format png|pict",
            "png also draws PDF pictures as PNG (default: PDF kept); pict keeps .pct",
        ),
        ("--no-preview", "Skip the saved thumbnail (<stem>-preview.png)"),
    ],
    output: "DIR/<stem>-picture-<n>.png (.jpg, .pct, .pdf or .bin), <stem>-bitmap-<n>.png,\n\
<stem>-eps-<n>.eps and <stem>-preview.png; prints 'wrote FILE (note)' per file,\n\
or 'no pictures found'.",
    examples: &[
        ("cwk images letter.cwk", "Pictures into the current folder"),
        (
            "cwk images --out pictures --no-preview letter.cwk",
            "Into pictures/, no thumbnail",
        ),
        (
            "cwk images --format pict letter.cwk",
            "Original QuickDraw pictures",
        ),
    ],
};

pub const TABLE: CommandHelp = CommandHelp {
    name: "table",
    aliases: &[],
    summary: "Spreadsheets and databases as CSV",
    about: "Prints the document's spreadsheet or database as CSV: formula results, formatted\n\
numbers and dates as shown, and the real field names as the header row. With --out,\n\
writes every spreadsheet and database in the document.",
    usage: "table [--out DIR] [--encoding NAME] <file>",
    arguments: &[FILE],
    options: &[
        (
            "--out DIR",
            "Write every table to DIR, created if needed\n(default: print the main table)",
        ),
        ENCODING,
    ],
    output: "CSV on standard output; with --out, DIR/<stem>-sheet<zone>.csv and\n\
DIR/<stem>-db<zone>.csv, printing 'wrote FILE' per table.",
    examples: &[
        ("cwk table budget.cws > budget.csv", "The spreadsheet as CSV"),
        ("cwk table --out csv report.cwk", "Every table into csv/"),
    ],
};
