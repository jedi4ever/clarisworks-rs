# Rasterising and scoring stage of tools/parity (see run.sh): headless Chromium through
# Playwright for the HTML and SVG pages, poppler for the PDF, numpy + Pillow for the scores.
# The image's Liberation fonts are replaced by the files the PDF writer embeds, so the
# browser draws with the same outlines (any difference left is the writers', not the fonts').
#   docker build -t cwk-parity -f tools/parity/Dockerfile .      (from the repository root)
FROM mcr.microsoft.com/playwright/python:v1.49.1-noble
RUN apt-get update -qq \
    && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends \
       poppler-utils python3-numpy python3-pil fontconfig \
    && rm -rf /var/lib/apt/lists/* \
    && python3 -m pip install -q --no-cache-dir --break-system-packages playwright==1.49.1 \
    && rm -rf /usr/share/fonts/truetype/liberation /usr/share/fonts/truetype/liberation2
COPY crates/clarisworks-render/fonts/*.ttf /usr/share/fonts/truetype/cwk/
RUN fc-cache -f >/dev/null
COPY tools/visual/score.py tools/parity/*.py /tools/
ENV HOME=/tmp PYTHONDONTWRITEBYTECODE=1
WORKDIR /work
