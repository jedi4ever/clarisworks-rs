//! Help for `cwk version` and `cwk self-update` (ADR 0055).

use super::CommandHelp;

pub const VERSION: CommandHelp = CommandHelp {
    name: "version",
    aliases: &[],
    summary: "Print the version, commit, build date, target and features",
    about: "Says exactly which cwk this is: the version, the git commit and date it was built\n\
from (SOURCE_DATE_EPOCH or the commit's date, so builds stay reproducible), the target it\n\
was built for and the cargo features compiled in. 'cwk --version' prints the short form.",
    usage: "version [--json]",
    arguments: &[],
    options: &[("--json", "One JSON object instead of text")],
    output: "Text (or JSON) on standard output.",
    examples: &[
        ("cwk version", "Version, commit, date, target, features"),
        ("cwk version --json | jq -r .commit", "Just the commit"),
    ],
};

pub const SELF_UPDATE: CommandHelp = CommandHelp {
    name: "self-update",
    aliases: &["update"],
    summary: "Replace this cwk with the latest release",
    about: "Asks GitHub for the latest release of jedi4ever/clarisworks-rs, and when it is newer\n\
downloads this platform's archive over HTTPS, checks it against the release's SHA256SUMS\n\
(a mismatch changes nothing) and swaps the running binary for the new one. Copies owned\n\
by a package manager (Homebrew, /usr/bin, cargo install) are left to it. See docs/install.md.",
    usage: "self-update [--check]",
    arguments: &[],
    options: &[("--check", "Only report whether a newer release exists")],
    output: "What it found and did on standard output; download progress on standard error.\n\
Exit code 1 when no release exists yet, the download fails or the checksum differs.",
    examples: &[
        ("cwk self-update --check", "Is there a newer release?"),
        ("cwk self-update", "Install it"),
    ],
};
