# OnlyOffice DocumentBuilder as a headless, output-only oracle: its x2t converter turns our
# DOCX/XLSX into PDF (convert_all.sh; docbuilder itself only builds the font cache here, it
# stamps a watermark on spreadsheets) so the print scorer can compare them (ADR 0078,
# docs/office-export.md). Image: 561 MB. OnlyOffice is
# AGPL-3.0: a test tool only, run as a separate program in this throwaway image, never linked,
# vendored or shipped. The network is used only while building; tools/office/onlyoffice_render.sh
# runs the container with --network none.
#   docker build -t cwk-onlyoffice tools/office
FROM debian:bookworm-slim@sha256:8fc23199a66929a35c183c2592c022cd5a99f07fd512fc0e1b9cee4b7329fe2c
ARG BUILDER_VERSION=10.0.5
ARG BUILDER_SHA256=f8a776d01f1d36c549efc586517175acaccdb59840f192ed399a1e67c9ee6dda
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update -qq \
    && apt-get install -y -qq --no-install-recommends ca-certificates curl xz-utils \
       fonts-liberation fontconfig libglib2.0-0 libxml2 libcurl4 \
    && curl -fsSL -o /tmp/builder.tar.xz \
       "https://github.com/ONLYOFFICE/DocumentBuilder/releases/download/v${BUILDER_VERSION}/onlyoffice-documentbuilder-linux-x86_64.tar.xz" \
    && echo "${BUILDER_SHA256}  /tmp/builder.tar.xz" | sha256sum -c - \
    && tar xJf /tmp/builder.tar.xz -C / \
    && rm /tmp/builder.tar.xz \
    && apt-get purge -y -qq curl xz-utils && apt-get autoremove -y -qq \
    && rm -rf /var/lib/apt/lists/*
COPY convert.docbuilder /opt/convert.docbuilder
# Build the font cache once (docbuilder scans the installed fonts on its first run).
RUN cd /opt/onlyoffice/documentbuilder && ./docbuilder /opt/convert.docbuilder >/dev/null 2>&1 || true
WORKDIR /work
