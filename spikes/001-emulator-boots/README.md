# Spike 001: emulator boots

Question: can a PowerPC Mac emulator run Mac OS 9 (for AppleWorks 6) headless, sandboxed in
Docker on the GPU box, driven and inspected without a human?

## Approach

- QEMU 8.2 `qemu-system-ppc -M mac99,via=pmu` from Ubuntu 24.04 packages, in a Docker image
  (`tools/emulator/Dockerfile`), container run with `--network none`, `--user` of the caller.
- System disk: Infinite Mac's prebuilt "Mac OS 9.2.2 HD" (300 MB), downloaded chunk by chunk
  from its CDN; every 256 KiB chunk is checked against its BLAKE2b name
  (`fetch_infinite_mac_disk.py`).
- Screen: QMP `screendump`; keyboard/mouse: QMP `send-key` / `input-send-event` (`qmp.py`).

## Results

| Step | Outcome |
|---|---|
| Boot the bare HFS volume | OpenBIOS: `No valid state has been set by load or init-program` (no partition map) |
| Add a minimal partition map | Mac OS ROM loads, then the flashing `?` disk (no ATA driver partition) |
| Use Infinite Mac's device header with Apple's driver partitions (`apm.py`) | Boots to the Finder in about 75 s |
| `usb-tablet` absolute pointer | ignored by Mac OS 9 |
| `usb-mouse` relative moves | accelerated (0.2x to 0.6x per unit depending on speed) |
| Closed-loop pointer (`pointer.py`: find the arrow in the screendump, move, repeat) | clicks land within 1 px, about 2 s per click |
| Shut down via Special > Shut Down | QEMU exits with status 0 |
| QEMU's user network (slirp) inside `--network none` | works; the guest gets 10.0.2.15 by DHCP |

## Verdict: VALIDATED

### What worked

- Mac OS 9.2.2 on QEMU mac99 boots unattended in about 75 s on the 24-core box (no KVM for PPC).
- Everything stays offline: Docker `--network none`, slirp only reaches processes in the container.

### What didn't

- Bare HFS volumes and a driverless partition map do not boot (see table).
- Absolute pointing (usb-tablet) is not supported by Mac OS 9.

### Surprises

- Infinite Mac ships the missing piece: `src/Data/Device Image Header (All Drivers).hda`.
- The arrow pointer is easy to find in a screendump (white-black-white tip, rows of 1..7 black
  pixels), but not over text (I-beam), so `pointer.py` homes to the menu bar when lost.

### Recommendation

Use QEMU mac99 + Mac OS 9.2.2 from Infinite Mac as the base; keep GUI steps few and replayable
(`replay.py` step files with colour checkpoints) and snapshot the installed disk.
