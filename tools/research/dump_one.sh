#!/bin/sh
# Writes libmwaw's annotated debug dump of one file to OUT_DIR/main-1.ascii.
# Usage: tools/research/dump_one.sh FILE OUT_DIR   (run from the worktree root)
set -eu
root=$(pwd)
mkdir -p "$2"
cd "$2"
LD_LIBRARY_PATH="$root/vendor-build/libmwaw-debug/src/lib/.libs" \
    "$root/vendor-build/libmwaw-debug/src/conv/raw/.libs/mwaw2raw" "$root/$1" > /dev/null 2>&1 || true
