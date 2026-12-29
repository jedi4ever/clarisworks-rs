# Sandbox for running a PowerPC Mac emulator (QEMU mac99) on Linux.
# Network is used only while building (apt). Run containers with --network none.
FROM ubuntu:24.04
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      qemu-system-ppc qemu-utils openbios-ppc seabios ipxe-qemu \
      hfsutils p7zip-full bchunk \
      ghostscript poppler-utils imagemagick ffmpeg fonts-dejavu-core python3-pil \
      python3 socat \
 && rm -rf /var/lib/apt/lists/*
WORKDIR /work
