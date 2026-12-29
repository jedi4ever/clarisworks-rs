# Scoring stage of tools/visual: pdftoppm + numpy + Pillow (build once, then see run.sh).
#   docker build -t cwk-visual tools/visual
FROM ubuntu:24.04
RUN apt-get update -qq \
    && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends \
       poppler-utils python3 python3-numpy python3-pil fonts-dejavu-core \
    && rm -rf /var/lib/apt/lists/*
COPY *.py /tools/
WORKDIR /work
