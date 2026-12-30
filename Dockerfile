# syntax=docker/dockerfile:1
# `cwk` as a container image (ADR 0058; usage: docs/install.md, "Docker"): one static binary
# on distroless "static" (CA certificates, time zones, a nonroot user; no shell, no libc).
#
# Two ways to get the binary, chosen with --build-arg CWK_BINARY=...:
#   source    (default) compile it here on Alpine (musl, static), for the build machine's
#             architecture:  docker build -t cwk .
#   prebuilt  copy the release's static binaries (what release.yml does, so the image holds
#             the same attested bytes as cwk-<tag>-linux-*.tar.gz); scripts/docker-context.sh
#             unpacks the archives into <dir>/amd64 and <dir>/arm64:
#             docker buildx build --platform linux/amd64,linux/arm64 \
#               --build-arg CWK_BINARY=prebuilt --build-context dist=<dir> .
ARG CWK_BINARY=source

FROM rust:1.101-alpine3.23@sha256:bb23459397cc77c1f1ba3b01b2ec60ac88b97ca4b8070f722828f49027aad1bd AS source
# musl-dev: ring's C code; python3: THIRD-PARTY-LICENSES.md (tools/licenses/third_party.py).
# Not version-pinned: the base image is pinned by digest, and Alpine drops old package versions.
# hadolint ignore=DL3018
RUN apk add --no-cache musl-dev python3
WORKDIR /build
COPY . .
# No .git in the build context: build.rs takes the commit and date from these (ADR 0055).
ARG CWK_GIT_COMMIT=unknown
ARG SOURCE_DATE_EPOCH
ARG CARGO_BUILD_JOBS
RUN --mount=type=cache,id=cwk-cargo-registry,target=/usr/local/cargo/registry \
    --mount=type=cache,id=cwk-target,target=/build/target \
    . scripts/release-flags.sh \
    && cargo build --release --locked -p cwk-cli \
    && mkdir -p /out \
    && cp target/release/cwk /out/cwk \
    && cp README.md CHANGELOG.md LICENSE NOTICE /out/ \
    && cp crates/clarisworks-render/fonts/LICENSE-OFL-1.1.txt /out/LICENSE-OFL-1.1-fonts.txt \
    && python3 tools/licenses/third_party.py /out/THIRD-PARTY-LICENSES.md \
    && /out/cwk --version

FROM scratch AS prebuilt
ARG TARGETARCH
# `dist` is a named build context (--build-context dist=DIR), not a stage.
# hadolint ignore=DL3022
COPY --from=dist ${TARGETARCH}/ /out/

FROM ${CWK_BINARY} AS binary

FROM gcr.io/distroless/static-debian13:nonroot@sha256:8ce6dd87e9823c5b48dcfb2c8604714ccb351ce59607327bcc4957448da279b5
ARG VERSION=dev
ARG REVISION=unknown
ARG CREATED
LABEL org.opencontainers.image.title="cwk" \
      org.opencontainers.image.description="Read and convert ClarisWorks and AppleWorks documents (PDF, HTML, SVG, Markdown, CSV), or browse a folder of them with cwk serve" \
      org.opencontainers.image.source="https://github.com/jedi4ever/clarisworks-rs" \
      org.opencontainers.image.url="https://github.com/jedi4ever/clarisworks-rs" \
      org.opencontainers.image.documentation="https://github.com/jedi4ever/clarisworks-rs/blob/main/docs/install.md#7-docker-after-the-first-release" \
      org.opencontainers.image.licenses="MIT" \
      org.opencontainers.image.version="${VERSION}" \
      org.opencontainers.image.revision="${REVISION}" \
      org.opencontainers.image.created="${CREATED}"
COPY --from=binary --chmod=755 /out/cwk /usr/local/bin/cwk
COPY --from=binary /out/README.md /out/CHANGELOG.md /out/LICENSE /out/NOTICE \
     /out/LICENSE-OFL-1.1-fonts.txt /out/THIRD-PARTY-LICENSES.md /usr/share/doc/cwk/
# `cwk self-update` refuses to touch the image's binary and says to pull instead.
ENV CWK_CONTAINER_IMAGE=ghcr.io/jedi4ever/clarisworks-rs
# Mount documents here; `cwk pdf letter.cwk` writes letter.pdf next to them.
WORKDIR /data
USER 65532:65532
EXPOSE 8640
ENTRYPOINT ["cwk"]
CMD ["--help"]
