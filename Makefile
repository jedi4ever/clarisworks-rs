# One entry point for every gate. `make check` is what the hooks run.
PYTHON ?= /usr/bin/python3

.PHONY: check fmt lint lint-md lint-python lint-shell lint-web test-web doc web image-oracle oracle test test-python file-size wasm wasm-smoke corpus differential coverage fuzz pdf-smoke page-oracle cli-docs history-chart history-timelapse writer-parity office-compare code-coverage code-coverage-bless

check: fmt lint lint-md lint-python lint-shell lint-web file-size doc test test-python test-web

fmt:
	cargo fmt --all -- --check
	cargo fmt --manifest-path desktop/Cargo.toml -- --check

lint:
	cargo clippy --workspace --all-targets -- -D warnings

# Python tooling: ruff lint + format check (config: ruff.toml).
lint-python:
	uvx --quiet ruff check tools scripts
	uvx --quiet ruff format --check tools scripts
	python3 tools/history/readme_matrix.py --check README.md

lint-shell:
	shellcheck .githooks/pre-commit .githooks/pre-push scripts/*.sh tools/visual/run.sh tools/parity/run.sh tools/emulator/*.sh tools/other-parsers/*.sh
	node --check tools/wasm/smoke.cjs
	node --check crates/cwk-cli/src/serve/app.js
	node --input-type=module --check < crates/cwk-cli/src/serve/pages.js

# Rustdoc for the workspace with warnings as errors: broken intra-doc links, and with
# `missing_docs` in the library crates every public item documented (ADR 0036).
doc:
	RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace --quiet

lint-md:
	uvx --quiet --from pymarkdownlnt pymarkdown -d md013,md024,md033 scan README.md AGENTS.md CHANGELOG.md docs spikes tools/emulator

test:
	cargo test --workspace --quiet

test-python:
	cd scripts && $(PYTHON) -m unittest -q test_check_file_size test_install_sh test_code_coverage test_homebrew_tap
	cd tools/corpus && $(PYTHON) -m unittest -q test_binhex4
	cd tools/coverage && $(PYTHON) -m unittest -q test_ascii_dump
	cd tools/visual && $(PYTHON) -m unittest -q test_report test_score
	cd tools/parity && $(PYTHON) -m unittest -q test_metrics test_report
	cd tools/emulator && $(PYTHON) -m unittest -q test_aw_words test_compare_pages test_line_breaks test_metrics_tools test_print_time test_ps_clips test_size_resource test_spacing_tools test_underline_tools test_word_misses test_words

file-size:
	$(PYTHON) scripts/check_file_size.py

wasm:
	CARGO_PROFILE_RELEASE_STRIP=none cargo build -p clarisworks-wasm --target wasm32-unknown-unknown --release

# The static web viewer (docs/web-viewer.md, ADR 0032). `make check` runs only the cheap
# parts (syntax check and unit tests of the page's JavaScript, Node 18+); `make web` builds
# web/dist (wasm-bindgen-cli at the Cargo.lock version; wasm-opt when installed).
lint-web:
	for f in web/src/*.js web/src/lib/*.js web/test/*.js; do node --check "$$f" || exit 1; done

test-web:
	cd web && node --test test/*.test.js

web:
	scripts/build-web.sh

# Browser end-to-end tests in headless Chrome (ADR 0053, docs/testing.md): crates/e2e
# (WebDriver via chromedriver) and the wasm exports (wasm-bindgen-test). Not in `make check`:
# needs Chrome and a matching chromedriver (CHROME, CHROMEDRIVER). `e2e-run` skips the build.
.PHONY: e2e e2e-run
e2e: web e2e-run

e2e-run:
	scripts/e2e.sh

# Needs wasm-bindgen-cli at the version in Cargo.lock, and Node.
wasm-smoke: wasm
	wasm-bindgen --target nodejs --out-dir target/wasm-node target/wasm32-unknown-unknown/release/clarisworks_wasm.wasm
	node tools/wasm/smoke.cjs $(CURDIR)/target/wasm-node/clarisworks_wasm.js

# Renders a few corpus files to PDF (skipped without the corpus).
pdf-smoke:
	scripts/pdf-smoke.sh

# Corpus and oracle (third-party files, never committed).
corpus:
	$(PYTHON) tools/corpus/fetch_corpus.py corpus

oracle:
	$(PYTHON) tools/corpus/make_oracle.py corpus

# Pictures libmwaw extracts (needs scripts/build-libmwaw-debug.sh).
page-oracle:
	$(PYTHON) tools/corpus/make_page_oracle.py corpus

image-oracle:
	$(PYTHON) tools/corpus/make_image_oracle.py corpus

differential:
	cargo run --quiet -p differential

# docs/cli.md from the help text (ADR 0033); `make test` fails when it drifts.
cli-docs:
	CWK_BLESS_CLI_DOCS=1 cargo test --quiet -p cwk-cli --test cli_doc_test

coverage:
	$(PYTHON) tools/coverage/coverage_report.py

# Rust line and region coverage per crate (cargo-llvm-cov; ADR 0054, docs/testing.md),
# checked against reports/code-coverage-baseline.txt. `make coverage` above is the other
# kind: which features of the format the corpus uses. An instrumented build of the whole
# test suite takes minutes, so it is not part of `make check`; CI runs it after a merge.
# Left out: unit-test files and test support, the wasm-bindgen glue (exercised by
# `make wasm-smoke` under Node), the differential tool (run by `make differential`) and the
# browser tests' crate e2e (run by `make e2e`; skipped here, ADR 0066).
CODE_COVERAGE_JSON ?= target/code-coverage.json
CODE_COVERAGE_IGNORE := (_test\.rs|/tests/|/test_support\.rs|clarisworks-wasm/src/(lib|viewer_bindings|viewer_page_bindings|viewer_office_bindings)\.rs)$$
CODE_COVERAGE_RUN = mkdir -p $(dir $(CODE_COVERAGE_JSON)) && cargo llvm-cov --workspace --exclude differential --exclude e2e \
	--json --output-path $(CODE_COVERAGE_JSON) --ignore-filename-regex '$(CODE_COVERAGE_IGNORE)'

code-coverage:
	@test -d corpus/files || { echo "code-coverage: fetch the corpus first (make corpus): the baseline counts its tests"; exit 2; }
	$(CODE_COVERAGE_RUN)
	$(PYTHON) scripts/code_coverage.py $(CODE_COVERAGE_JSON) --baseline reports/code-coverage-baseline.txt

# After adding tests: store the new numbers as the baseline (commit the file).
code-coverage-bless:
	@test -d corpus/files || { echo "code-coverage-bless: fetch the corpus first (make corpus)"; exit 2; }
	$(CODE_COVERAGE_RUN)
	$(PYTHON) scripts/code_coverage.py $(CODE_COVERAGE_JSON) --write-baseline reports/code-coverage-baseline.txt

# Optional gates that need extra tools (ADR 0017); not part of `make check`.
MSRV := $(shell sed -n 's/^rust-version = "\(.*\)"/\1/p' Cargo.toml)
KSC ?= kaitai-struct-compiler
.PHONY: deny msrv ksy-check licenses

# Licences, advisories, sources (config: deny.toml). Needs `cargo install cargo-deny`.
deny:
	cargo deny check

# Builds with the oldest Rust the workspace claims (rust-version in Cargo.toml).
msrv:
	rustup toolchain install $(MSRV) --profile minimal
	cargo +$(MSRV) check --workspace --all-targets

# The Kaitai spec docs/format/clarisworks.ksy against the corpus and our parser.
# Needs Java + the Kaitai Struct compiler (KSC=path) and uv.
ksy-check:
	cargo build --quiet --release -p cwk-cli
	KSC=$(KSC) uv run --no-project --quiet --with 'kaitaistruct==0.11' python tools/spec/check_ksy.py corpus
# Coverage-guided fuzzing of clarisworks::parse (needs nightly + cargo-fuzz, see
# docs/fuzzing.md). FUZZ_SECONDS bounds the run; crashes land in fuzz/artifacts/.
FUZZ_SECONDS ?= 300
fuzz:
	cd fuzz && cargo +nightly fuzz run parse -- -max_total_time=$(FUZZ_SECONDS) -max_len=131072 -rss_limit_mb=2048 -timeout=10

# Release binaries cross-compiled with cargo-zigbuild + Zig (ADR 0020, docs/building.md).
# Not part of `make check`. Output in target/dist/.
.PHONY: macos dist-linux
macos:
	scripts/build-macos.sh

licenses:
	$(PYTHON) tools/licenses/third_party.py target/THIRD-PARTY-LICENSES.md

dist-linux:
	scripts/build-linux-musl.sh x86_64
	scripts/build-linux-musl.sh aarch64

# The desktop app (ADR 0043, docs/desktop.md): Tauri v2 around web/dist, its own workspace in
# desktop/. Needs `make web` first and webkit2gtk-4.1 on Linux (or scripts/desktop-docker.sh).
# Not part of `make check`, which must pass without webkit2gtk; rustfmt of desktop/ is.
.PHONY: desktop desktop-frontend desktop-check desktop-deny desktop-docker
TAURI_CLI_VERSION := 2.13.1
TAURI ?= npx --yes @tauri-apps/cli@$(TAURI_CLI_VERSION)

desktop-frontend:
	scripts/build-desktop-frontend.sh

desktop-check: desktop-frontend
	cd desktop && cargo fmt -- --check
	cd desktop && cargo clippy --locked --all-targets -- -D warnings
	cd desktop && cargo test --locked --quiet

# The installers for this OS into desktop/target/release/bundle/ (TAURI=cargo-tauri works too).
desktop: desktop-frontend
	cd desktop && $(TAURI) build

desktop-deny:
	cargo deny --manifest-path desktop/Cargo.toml check

desktop-docker:
	scripts/desktop-docker.sh all

# docs/media/progress.svg, the chart in docs/HISTORY.md (matplotlib via uv, not a project dependency).
history-chart:
	uv run -q --with matplotlib tools/history/progress_chart.py docs/media/progress.svg

# docs/media/timelapse.{mp4,gif,png}: the capability checklist over the git history (needs ffmpeg).
history-timelapse: history-readme
	uv run -q --with matplotlib tools/history/timelapse.py docs/media

# README.md's Status table: the same capability list as the timelapse (checked by lint-python).
history-readme:
	python3 tools/history/readme_matrix.py README.md

# Word and Excel exports (docs/office-export.md, ADR 0078): every file of OFFICE_CORPUS as
# DOCX/XLSX, rendered by OnlyOffice (tools/office/Dockerfile, --network none), scored with the
# print scorer against our PDF and, with OFFICE_GOLDENS, AppleWorks's print; structural
# re-reads (python-docx, openpyxl via uv) and the side-by-side gallery in OFFICE_WORK/gallery.
# Needs Docker and uv; not part of `make check`.
OFFICE_CORPUS ?= corpus/files
OFFICE_WORK ?= reports/office
OFFICE_GOLDENS ?=
office-compare:
	cargo build --release -p cwk-cli
	tools/office/export_corpus.sh target/release/cwk $(OFFICE_CORPUS) $(OFFICE_WORK)
	tools/office/score.sh $(OFFICE_WORK) $(OFFICE_GOLDENS)
	uv run -q --with python-docx --with openpyxl python tools/office/structural.py $(OFFICE_WORK)
	tools/office/gallery.sh $(OFFICE_WORK)
	tools/office/text_loss.sh $(OFFICE_WORK)

# Writer parity (docs/learnings/writer-parity.md): our HTML and SVG pages against our PDF
# pages, rendered by headless Chromium and poppler in the cwk-parity image (needs Docker;
# not part of `make check`). PARITY_CORPUS / PARITY_WORK pick the input and the output.
PARITY_CORPUS ?= corpus/files
PARITY_WORK ?= $(or $(TMPDIR),/tmp)/writer-parity
writer-parity:
	cargo build --release -p cwk-cli
	cargo build --release -p clarisworks-render --example writer_census
	tools/parity/run.sh target/release/cwk $(PARITY_CORPUS) $(PARITY_WORK) --public \
	  --census target/release/examples/writer_census
