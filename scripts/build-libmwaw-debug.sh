#!/usr/bin/env bash
# Builds libmwaw with --enable-full-debug into vendor-build/libmwaw-debug.
# Its mwaw2raw writes annotated main-1.ascii dumps used by the coverage report.
# Needs: git, autoconf, automake, libtool, pkg-config, g++, librevenge-dev.
set -euo pipefail
dir=vendor-build/libmwaw-debug
if [ ! -d "$dir" ]; then
  git clone -q --depth 1 https://git.code.sf.net/p/libmwaw/libmwaw "$dir"
fi
cd "$dir"
./autogen.sh >/dev/null
./configure --disable-werror --without-docs --enable-full-debug >/dev/null
make -j"$(nproc)" >build.log 2>&1
echo "built $dir/src/conv/raw/.libs/mwaw2raw ($(git log -1 --format=%h))"
