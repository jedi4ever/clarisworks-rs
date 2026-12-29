# 0033. Conventional CLI help from a hand-written help module, not clap

Status: accepted (2026-12-29)

## Context

`cwk --help`, `-h`, `help` and `cwk` alone printed one usage block with every command and
option crammed together: no descriptions, no defaults, no output file names, no examples, no
per-command help and no `--version`. Every error, a bad flag or a file that failed to convert,
exited with 2 and repeated the whole block. The README copied the gaps into a "Command notes"
list.

The parser (`args.rs`, `md_args.rs`, `serve/args.rs`) is about 150 lines without
dependencies. It shares one option set across the document commands, accepts options before
or after the file, and accepts options a command ignores (`cwk text --out x f`). Scripts in
`tools/visual`, `tools/survey`, `tools/emulator` and the tests call `cwk`, so every invocation
that works today must keep working.

## Decision

1. **Keep the hand-written parser; add a `help` module** (`crates/cwk-cli/src/help/`). Each
   command's help is data (`CommandHelp`: name, aliases, one-line summary, 2-3 lines about
   it, usage, arguments, options with meaning and default, output naming, examples) in one
   file per group (`inspect`, `convert`, `extract`, `browse`); `help/mod.rs` lays it out in
   the git/cargo shape (`Usage:`, `Options:` with long-only flags aligned after `-h, --help`,
   `Examples:`).
2. **Entry points.** `cwk --help` / `-h` / `help`: a one-line description, usage, the
   commands grouped Inspect (info, text, json), Convert (pdf, html, md, svg), Extract
   (images, table), Browse (serve) with one-line summaries, global options, examples, and a
   pointer to `cwk help <command>`. `cwk help <command>`, `cwk <command> --help` and `-h`
   anywhere after the command print that command's help. `cwk --version` / `-V` prints the
   version and the licence. Help goes to stdout with exit 0.
3. **Exit codes.** 2 for a usage error (unknown command or option, missing file, bad value,
   `serve` refusing a host), printed as `cwk: <message>`, the command's usage line and
   `Run 'cwk <command> --help'`; 1 for a runtime failure (unreadable file, parse or write
   error, failure to bind); `cwk` alone prints the overview on stderr with 2. Dispatch is in
   `cli.rs` (`Failure::Usage` / `Failure::Runtime`); `serve` splits into `options` (usage)
   and `run` (runtime).
4. **`docs/cli.md` is generated from the help text** (`make cli-docs`); the test
   `cli_doc_test` fails when it differs from `cwk --help` and `cwk help <command>`.
5. **Parsing is unchanged**: same flags, defaults, aliases (`markdown`) and leniency;
   `args_compat_test.rs` pins the invocations the tools use.

## Alternatives

- **clap 4 (derive)**, measured on a two-subcommand program with `default-features = false`
  and `std, help, usage, error-context, derive` (clap 4.5.53, release build on this box):
  binary 446 KB → 996 KB (+550 KB), clean release build 0.1 s → 6.5 s, six new crates
  (clap, clap_builder, clap_derive, clap_lex, anstyle, heck) plus **a second `syn` major**
  (clap_derive uses syn 2, our tree already builds syn 3 for serde). Licences are MIT/Apache
  and it would stay out of the library and wasm crates. Rejected because:
  - Groups of commands under headings (Inspect/Convert/...) are not a clap feature; it
    would need a hand-written `help_template` anyway, so the overview stays custom code.
  - Backward compatibility: clap gives each subcommand its own options, so today's accepted
    invocations with a shared or ignored option would become errors unless every option is
    declared on every subcommand (`global`), which then shows up in every command's help.
  - The output naming, defaults and examples are prose either way; clap would add the
    dependency but not remove the text.
- **Help strings next to each parser arm**: shorter diff, but the overview, per-command help
  and `docs/cli.md` would each need to collect them; one data table serves all three.

## Consequences

- Adding an option means adding it to the parser and to its command's `CommandHelp`; the
  help test lists every command's options and fails if one is missing from the help.
- `docs/cli.md` must be regenerated (`make cli-docs`) when help text changes.
- Scripts that relied on exit code 2 for a failed conversion now see 1 (survey records the
  code; the visual tools only test for 0).
