"""The timelapse's capability checklist and captions, curated by hand from the git history.

Every time is the first-parent merge (or direct commit) on `main` that landed the step, UTC,
from `git log --first-parent main`; the wording follows CHANGELOG.md. A capability with only
a "partial" step stays amber at the end (as it is in the code today).
"""

PARTIAL, DONE = "partial", "done"

# column title -> [(tile label, [(time, state), ...])]
COLUMNS: list[tuple[str, list[tuple[str, list[tuple[str, str]]]]]] = [
    (
        "Read the file",
        [
            ("Header & kind", [("12-29 09:36", DONE)]),
            ("Text frames & runs", [("12-29 09:36", DONE)]),
            ("Footnotes, fields", [("12-29 10:40", DONE)]),
            ("Fonts & encodings", [("12-29 10:40", PARTIAL), ("12-29 10:53", DONE)]),
            ("Rulers & styles", [("12-29 10:53", DONE)]),
            ("Character styles", [("12-29 14:36", PARTIAL)]),
            ("Cell formats", [("12-29 14:36", DONE)]),
            ("Links, bookmarks", [("12-29 16:20", DONE)]),
        ],
    ),
    (
        "Pictures",
        [
            ("PICT pictures", [("12-29 09:51", DONE)]),
            ("Saved preview", [("12-29 09:51", DONE)]),
            ("Painting bitmaps", [("12-29 10:38", DONE)]),
            ("Embedded EPS", [("12-29 10:38", DONE)]),
            ("QuickTime pictures", [("12-29 12:50", DONE)]),
            ("Picture placement", [("12-29 12:58", DONE)]),
            ("PDF pictures", [("12-29 17:35", PARTIAL), ("12-30 11:25", DONE)]),
            ("Turned & mirrored", [("12-30 11:14", DONE)]),
        ],
    ),
    (
        "Layout & print",
        [
            ("Shapes & lines", [("12-29 12:08", DONE)]),
            ("Groups & frames", [("12-29 12:08", DONE)]),
            ("Gradients, patterns", [("12-29 13:55", PARTIAL), ("12-29 17:35", DONE)]),
            ("Rotation", [("12-29 17:35", PARTIAL), ("12-30 08:24", DONE)]),
            ("Columns & wrap", [("12-29 13:57", PARTIAL), ("12-29 17:33", DONE)]),
            ("Page fields", [("12-29 16:17", DONE)]),
            ("Print-record paper", [("12-30 02:06", DONE)]),
            ("Sheet print setup", [("12-30 08:20", DONE)]),
            ("Drawing page grid", [("12-30 08:24", DONE)]),
            ("Database layouts", [("12-30 10:04", DONE)]),
            ("Sheets in drawings", [("12-30 11:14", DONE)]),
            ("Charts", [("12-30 11:14", PARTIAL)]),
        ],
    ),
    (
        "Outputs & apps",
        [
            ("Command line", [("12-29 09:36", DONE)]),
            ("WebAssembly", [("12-29 09:36", DONE)]),
            ("Tables as CSV", [("12-29 10:45", DONE)]),
            ("PDF", [("12-29 10:50", PARTIAL), ("12-29 11:26", DONE)]),
            ("HTML", [("12-29 11:49", DONE)]),
            ("cwk serve viewer", [("12-29 11:53", DONE)]),
            ("macOS + Linux", [("12-29 11:55", DONE)]),
            ("SVG", [("12-29 12:08", DONE)]),
            ("Markdown", [("12-29 14:20", DONE)]),
            ("Static web viewer", [("12-29 17:16", DONE)]),
            ("Desktop app", [("12-30 07:23", DONE)]),
            ("Windows", [("12-30 07:23", DONE)]),
        ],
    ),
    (
        "Proof",
        [
            ("libmwaw diff", [("12-29 09:36", DONE)]),
            ("Fuzzing, limits", [("12-29 10:38", DONE)]),
            ("Thumbnail check", [("12-29 11:59", DONE)]),
            ("libmwaw parity", [("12-29 14:36", PARTIAL)]),
            ("Privacy audit", [("12-29 19:57", DONE)]),
            ("CLI help", [("12-29 20:26", DONE)]),
            ("Release CI", [("12-29 11:55", PARTIAL), ("12-29 20:48", DONE)]),
            ("SDK docs", [("12-29 21:24", DONE)]),
            ("AppleWorks oracle", [("12-29 21:50", PARTIAL), ("12-30 00:49", DONE)]),
            ("MIT licence", [("12-29 20:15", PARTIAL), ("12-30 11:07", DONE)]),
        ],
    ),
]

# The caption under the clock: the latest of these at each moment (merge subjects, shortened).
CAPTIONS = [
    ("12-29 09:36", "First slice: header, text, CLI, WebAssembly"),
    ("12-29 10:38", "Pictures: painting bitmaps, embedded EPS"),
    ("12-29 10:45", "Spreadsheets and databases as CSV"),
    ("12-29 10:50", "A native PDF renderer"),
    ("12-29 10:53", "Page setup, fonts, encodings, rulers"),
    ("12-29 11:49", "HTML writer"),
    ("12-29 11:53", "cwk serve: the viewer in the CLI"),
    ("12-29 11:55", "macOS and Linux builds"),
    ("12-29 11:59", "Ruler 2: AppleWorks's saved thumbnails"),
    ("12-29 12:08", "Graphics: shapes, lines, groups"),
    ("12-29 12:58", "Picture placement, QuickTime pictures"),
    ("12-29 13:28", "libmwaw parity inventory: 64 features"),
    ("12-29 13:57", "Mac font metrics, columns, text wrap"),
    ("12-29 14:20", "Markdown writer"),
    ("12-29 14:36", "libmwaw parity: cell formats, lists"),
    ("12-29 16:17", "Page fields, footnotes, sub/superscript"),
    ("12-29 17:16", "Static web viewer, all in the browser"),
    ("12-29 17:35", "Page breaks from the saved columns"),
    ("12-29 19:57", "Privacy audit over the whole history"),
    ("12-29 20:26", "Conventional CLI help, licences"),
    ("12-29 21:24", "SDK docs for Rust and JavaScript"),
    ("12-29 21:50", "Ruler 3: AppleWorks 6 prints in an emulator"),
    ("12-29 23:44", "A natural library API"),
    ("12-30 00:49", "AppleWorks gets 320 MB: every file prints"),
    ("12-30 02:06", "Fix the ruler: words 77.5 % → 97.8 %"),
    ("12-30 07:23", "Desktop app: macOS, Linux, Windows"),
    ("12-30 08:10", "Word processing: whole-point widths"),
    ("12-30 08:20", "Spreadsheets: saved print settings"),
    ("12-30 08:24", "Drawings: the whole page grid"),
    ("12-30 10:04", "Databases: the current layout"),
    ("12-30 11:07", "MIT licence"),
    ("12-30 11:14", "Embedded sheets and charts"),
    ("12-30 11:25", "PDF pictures drawn everywhere"),
]
