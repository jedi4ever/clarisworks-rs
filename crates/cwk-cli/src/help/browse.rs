//! Help for `cwk serve`.

use super::CommandHelp;

pub const SERVE: CommandHelp = CommandHelp {
    name: "serve",
    aliases: &[],
    summary: "Browse a folder of documents in a web browser",
    about: "Serves a folder to a browser: a searchable file tree and, per document, the page\n\
view, info, text, tables, pictures, PDF, JSON and Markdown, with a pages grid (g), an\n\
info pane (i) and the page in the address (?page=N). Nothing outside --root is\n\
reachable. There is no login: keep it on a private address. See docs/viewer.md.",
    usage: "serve [--root DIR] [--host ADDR] [--port N] [options]",
    arguments: &[],
    options: &[
        ("--root DIR", "Folder to serve (default: the current folder)"),
        ("--host ADDR", "Address to bind (default: 127.0.0.1)"),
        ("--port N", "Port (default: 8640; 0 picks a free one)"),
        ("--allow-any-host", "Allow binding every interface (0.0.0.0, ::)"),
        (
            "--encoding NAME",
            "Default text encoding: auto, mac-roman, windows-1252 or\nshift-jis (default: auto)",
        ),
        ("--workers N", "Requests handled at once, 1 to 64 (default: 4)"),
        ("--cache-mb N", "Conversion cache size in MiB (default: 256)"),
    ],
    output: "Prints 'cwk serve: serving on http://ADDR:PORT/' on standard error and runs\n\
until stopped. Pictures are shrunk for the screen only; downloads are full size.",
    examples: &[
        ("cwk serve --root old-docs", "http://127.0.0.1:8640/"),
        ("cwk serve --root old-docs --port 0", "Any free port"),
        (
            "cwk serve --host 100.64.0.1 --root docs",
            "A private (e.g. VPN) address",
        ),
    ],
};
