# Working on clarisworks-rs

Rules for anyone changing this repo, human or agent.

1. **Tests first.** Write the failing test (unit test next to the code, or an integration test
   in `crates/*/tests/` using the synthetic file builder in `tests/support/`), watch it fail,
   then implement.
2. **Small files.** No `.rs`, `.py` or `.sh` file over 200 lines (`scripts/check_file_size.py`
   enforces it). One module per structure of the format (`header.rs`, `text_frame.rs`, …).
3. **Names say what things are.** Types and functions are named after the format concept
   (`TextFrame`, `parse_descriptors`, `ChunkDescriptor`), never `utils` or `helpers`.
4. **Never guess.** A structure that does not validate is skipped, not half-decoded. Every
   read goes through `ByteReader`, which returns `None` past the end; no panics on bad input.
5. **Clean parser, not a port.** Never translate or paste libmwaw (or other) code. Take facts
   from published notes, libmwaw's output and debug dumps, and corpus experiments, and cite
   each fact's source in `docs/format/` (ADR 0002).
6. **Differential gate.** After a parser change run `make differential`. The matching count
   may not drop below `reports/differential-baseline.txt` (raw) or
   `reports/differential-adjusted-baseline.txt` (matches plus reviewed libmwaw quirks); raise
   them when they grow. A file counts as a libmwaw quirk only through an entry in
   `reports/libmwaw-quirks.tsv` with its exact difference and the reason (ADR 0056), after
   checking AppleWorks's own print; a changed difference makes the entry stale and fails the run.
7. **Record decisions and dead ends.** A new decision gets an ADR in `docs/adrs/`; a failed
   approach gets an entry in `docs/DEAD-ENDS.md` (tried / observed / why).
8. **No third-party files in git.** The corpus is fetched by `make corpus` into `corpus/`.
9. **Lint clean.** Rust, Python, shell and Markdown are linted (README, Linting). Fix the
   cause; an exception is a local `#[allow]`/`noqa` with a comment saying why.
10. **Document the public API.** Every public item of the library crates needs a doc comment
   (`missing_docs`, checked by `make doc`); a new wasm export needs a line in
   `docs/javascript.md`. Examples in `docs/library.md` are compiled by `cargo test`: keep them
   compiling, and add a recipe there for a new user-facing feature (ADR 0036).
11. **Gates.** `make check` must pass; the hooks run it on commit and (in a clean worktree)
   on push.
12. **Cap before you allocate.** A length, count or size read from the file never sizes an
   allocation or a loop on its own: check it against the zone that contains it and, for new
   structures, add a cap to `Limits` (`limits.rs`, ADR 0017). New dependencies must pass
   `make deny` (permissive licences only).
13. **Log upstream bugs.** When a comparison shows libmwaw, a decoder crate or another tool is
   wrong (not just different), add a row with the sample file and numbers to
   `docs/learnings/upstream-issues.md`. Never file issues yourself; the maintainer decides.
