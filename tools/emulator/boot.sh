#!/usr/bin/env bash
# Start Mac OS 9 (QEMU mac99) in the cwk-emu container, detached, with no network.
# Usage: boot.sh RUN_DIR [CDROM_IMAGE]
#   RUN_DIR holds system.img (partitioned, see apm.py) or system.qcow2 (an overlay whose
#   backing file is in CWK_EMU_CACHE, default $CWK_EMU_HOME/cache, mounted at /cache);
#   data.img is attached when present.
#   The QMP socket is RUN_DIR/qmp.sock (drive it with qmp.py through `docker exec`); a
#   second one, qmp-debug.sock, takes screenshots while a script holds the first.
#   Guest network (QEMU user mode, nothing leaves the container): 10.0.2.101:80 goes to
#   signal_receive.py (RUN_DIR/signals.log), the guest-to-host signal channel.
# Env: CWK_EMU_HOME (cache and work root, default ~/cwk-emu), CWK_EMU_NAME (container name, default cwk-emu-run), CWK_EMU_TOOLS (dir with qmp.py),
#      CWK_EMU_PCAP (non-empty: write the guest's network traffic to RUN_DIR/net.pcap),
#      CWK_EMU_RAM (guest RAM in MB, default 512).
set -euo pipefail

run_dir=$(cd "${1:?usage: boot.sh RUN_DIR [CDROM_IMAGE]}" && pwd -P)
cdrom=${2:-}
name=${CWK_EMU_NAME:-cwk-emu-run}
tools=${CWK_EMU_TOOLS:-$(cd "$(dirname "$0")" && pwd -P)}

drives=(-drive "file=/work/system.img,format=raw,media=disk")
mounts=(-v "$run_dir:/work" -v "$tools:/tools:ro")
if [[ -f "$run_dir/system.qcow2" ]]; then  # overlay on a ready image in $CWK_EMU_CACHE
  drives=(-drive "file=/work/system.qcow2,format=qcow2,media=disk")
  mounts+=(-v "$(realpath "${CWK_EMU_CACHE:-${CWK_EMU_HOME:-$HOME/cwk-emu}/cache}"):/cache:ro")
fi
if [[ -f "$run_dir/data.img" ]]; then
  drives+=(-drive "file=/work/data.img,format=raw,media=disk")
fi
if [[ -n "$cdrom" ]]; then
  mounts+=(-v "$(realpath "$cdrom"):/cdrom.iso:ro")
  drives+=(-drive "file=/cdrom.iso,format=raw,media=cdrom")
fi

pcap=()  # CWK_EMU_PCAP=1: record guest network traffic to RUN_DIR/net.pcap
if [[ -n "${CWK_EMU_PCAP:-}" ]]; then
  pcap=(-object "filter-dump,id=dump0,netdev=net0,file=/work/net.pcap")
fi
docker rm -f "$name" >/dev/null 2>&1 || true
rm -f "$run_dir/qmp.sock"
docker run -d --name "$name" --network none --user "$(id -u):$(id -g)" "${mounts[@]}" \
  cwk-emu:latest qemu-system-ppc -M mac99,via=pmu -m "${CWK_EMU_RAM:-512}" -boot c -g 1024x768x32 \
  -prom-env 'auto-boot?=true' -prom-env 'vga-ndrv?=true' \
  "${drives[@]}" -device usb-kbd -device usb-mouse -display none \
  -netdev "user,id=net0,guestfwd=tcp:10.0.2.101:80-cmd:python3 /tools/signal_receive.py /work/signals.log" \
  -device sungem,netdev=net0 "${pcap[@]}" \
  -qmp unix:/work/qmp.sock,server,nowait -qmp unix:/work/qmp-debug.sock,server,nowait \
  -serial file:/work/serial.log >/dev/null
for _ in $(seq 50); do
  [[ -S "$run_dir/qmp.sock" ]] && break
  sleep 0.2
done
echo "started $name (QMP: $run_dir/qmp.sock)"
