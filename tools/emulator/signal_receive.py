#!/usr/bin/env python3
"""Answer one HTTP request from the guest and log its path: a guest-to-host signal channel.

QEMU's user network starts this per connection
(``guestfwd=tcp:10.0.2.101:80-cmd:python3 signal_receive.py LOG``). The guest job fetches
``http://10.0.2.101/<event>/<doc>`` with URL Access Scripting; the host's print loop
(print_loop.py) follows LOG to know when a document is open and ready to print.

Usage: signal_receive.py LOG_FILE
"""

import os
import sys
import time


def main() -> None:
    """Entry point: read the request head, log the path, reply 200 with a tiny body."""
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    head = bytearray()
    while b"\r\n\r\n" not in head and b"\n\n" not in head and len(head) < 8192:
        block = os.read(0, 4096)
        if not block:
            break
        head += block
    parts = bytes(head).split(b" ", 2)
    path = parts[1].decode("ascii", "replace") if len(parts) > 1 else "?"
    with open(sys.argv[1], "a") as log:
        log.write(f"{time.time():.1f} {path}\n")
    body = b"ok\n"
    reply = b"HTTP/1.0 200 OK\r\nContent-Type: text/plain\r\nContent-Length: %d\r\n\r\n" % len(body)
    os.write(1, reply + body)


if __name__ == "__main__":
    main()
