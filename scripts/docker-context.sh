#!/usr/bin/env bash
# Unpacks the static Linux release archives into the Docker build context the Dockerfile's
# `prebuilt` stage copies from (ADR 0058): OUT/amd64/ and OUT/arm64/, each with `cwk` and
# the licence files of cwk-<tag>-linux-x86_64.tar.gz / cwk-<tag>-linux-aarch64.tar.gz.
#
#   scripts/docker-context.sh ARCHIVES OUT
#   docker buildx build --platform linux/amd64,linux/arm64 \
#     --build-arg CWK_BINARY=prebuilt --build-context dist=OUT .
#
# A missing archive leaves its architecture out; the platforms that exist are printed as
# a --platform value on the last line.
set -euo pipefail

if [ "$#" -ne 2 ]; then
    echo "usage: $0 ARCHIVES OUT" >&2
    exit 2
fi
archives=$1
out=$2
mkdir -p "$out"
platforms=()
for pair in x86_64:amd64 aarch64:arm64; do
    arch=${pair%%:*}
    docker_arch=${pair##*:}
    found=()
    for archive in "$archives"/cwk-*-linux-"$arch".tar.gz; do
        [ -e "$archive" ] && found+=("$archive")
    done
    if [ "${#found[@]}" -eq 0 ]; then
        echo "no cwk-*-linux-$arch.tar.gz in $archives: linux/$docker_arch left out" >&2
        continue
    fi
    if [ "${#found[@]}" -gt 1 ]; then
        echo "more than one linux-$arch archive in $archives: ${found[*]}" >&2
        exit 1
    fi
    stage=$(mktemp -d)
    tar -xzf "${found[0]}" -C "$stage"
    rm -rf "${out:?}/$docker_arch"
    mv "$stage"/cwk-*-linux-"$arch" "$out/$docker_arch"
    rmdir "$stage"
    [ -x "$out/$docker_arch/cwk" ] || { echo "${found[0]} holds no executable cwk" >&2; exit 1; }
    platforms+=("linux/$docker_arch")
done
if [ "${#platforms[@]}" -eq 0 ]; then
    echo "no Linux archives in $archives" >&2
    exit 1
fi
(IFS=,; echo "${platforms[*]}")
