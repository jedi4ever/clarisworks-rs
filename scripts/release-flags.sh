# Sourced by the release build scripts (scripts/build-*.sh); not executable on its own.
# Panic messages embed source paths. Rewrite the cargo home and the checkout so a released
# binary does not carry the build machine's home directory.
# shellcheck shell=bash
cargo_home="${CARGO_HOME:-$HOME/.cargo}"
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$cargo_home=/cargo --remap-path-prefix=$PWD=/build"
