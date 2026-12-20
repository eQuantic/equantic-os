#!/usr/bin/env python3
"""Boots the desktop image the way a person tries it, and checks it from the host over VNC.

`./eqos run desktop --display` serves the image's screen over VNC, on the host's loopback only and
with a password made for that boot. This runs it in a terminal of its own (a pseudo-terminal, so the
serial console is interactive, as in a person's terminal), reads the address and the password forge
prints, and then, as a VNC client on the host:

1. requires the server to refuse a wrong password, the port to be closed on the host's other
   addresses, and `./eqos screen --url` to give the address and password forge printed;
2. waits for the session as it starts outside a test boot: the top bar, the software probe's window,
   the dma-buf probe's window on top of it, and the dock with their two apps, read from the screen;
3. drags the dma-buf window by its bar to the left edge and holds it there until the left half's
   preview shows, as a person waits for it, then lets go: the window snaps to the left half, and the
   snap assist dims the right half;
4. presses Escape: the assist closes.

Then it types `systemctl poweroff` on the console and requires forge to exit cleanly. Each
screenshot is kept in out/images/desktop/vnc/, with the console's log; a check that never matches
fails with the screenshot it last read.

    scripts/check-desktop-over-vnc.py              # boots the desktop and checks it
    scripts/check-desktop-over-vnc.py --self-test  # the VNC password's DES, without a boot

VNC's password authentication encrypts the server's challenge with DES, which Python's standard
library lacks: the openssl command does it.
"""

import fcntl
import os
import re
import socket
import struct
import subprocess
import sys
import termios
import threading
import time
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# What forge prints when it serves the screen.
ADDRESS = re.compile(r"screen\s+vnc://localhost:(\d+)\s+password\s+(\S+)")
# Every boot's report from boot-check, test boot or not: every system unit started.
BOOT_OK = "EQUANTICOS_BOOT_OK"
BOOT_FAIL = "EQUANTICOS_BOOT_FAIL"

# Points on the 1280x800 screen and the colour each must show, as the desktop test reads them
# (images/desktop/image.toml): the software window at 320,180, 640x400, and the dma-buf window at
# 400,230, 480x300, on top of it, each with its 32 px bar above it.
SESSION = [
    ((64, 400), "#0f2540", "the desktop, left of the windows"),
    ((1216, 400), "#0f2540", "the desktop, right of the windows"),
    ((640, 14), "#1f416c", "the top bar's glass"),
    ((330, 190), "#80b85c", "the software window, beside the dma-buf one"),
    ((640, 380), "#acf27f", "the dma-buf window, on top"),
    # Two tiles make the dock 134 px wide from x=573; each tile's running dot is 36 px in from its
    # side, 62 px from the next one.
    ((609, 781), "#c3ccd9", "the dock: the first app's running dot"),
    ((671, 781), "#c3ccd9", "the dock: the second app's running dot"),
]
# The dma-buf window's bar, and where it is dragged: the left edge, 40 % down.
BAR = (640, 214)
LEFT_EDGE = (0, 320)
# Held at the edge, the left half's preview: its rim, and inside it over the plain desktop, clear of
# the software window and its shadow (the colours the desktop test reads).
PREVIEW = [
    ((320, 34), "#558fc8", "the left half's preview, its rim"),
    ((150, 100), "#1b3758", "the left half's preview, inside"),
]
SNAPPED = [
    ((320, 400), "#acf27f", "the dma-buf window, in the left half"),
    ((630, 690), "#acf27f", "the dma-buf window, down to the dock's reserve"),
    ((1200, 100), "#0e1e35", "the right half, dimmed by the snap assist"),
]
ASSIST_CLOSED = [
    ((320, 400), "#acf27f", "the dma-buf window, still in the left half"),
    ((1200, 100), "#0f2540", "the right half, no longer dimmed"),
]
ESCAPE = 0xFF1B
# The colours are the compositor's; llvmpipe and the glass round a step or two apart.
TOLERANCE = 2


def fail(why):
    print(f"FAIL: {why}", file=sys.stderr)
    sys.exit(1)


def des(key, block):
    """One DES block in ECB mode, through openssl: OpenSSL 3 keeps DES in its legacy provider."""
    for providers in ([], ["-provider", "legacy", "-provider", "default"]):
        out = subprocess.run(
            ["openssl", "enc", "-des-ecb", "-nopad", "-nosalt", "-K", key.hex(), *providers],
            input=block,
            capture_output=True,
        )
        if out.returncode == 0 and len(out.stdout) == len(block):
            return out.stdout
    fail(f"openssl cannot encrypt with DES: {out.stderr.decode(errors='replace').strip()}")


def vnc_key(password):
    """VNC's DES key: the password's first eight bytes, zero-padded, each byte's bits reversed."""
    key = password.encode()[:8].ljust(8, b"\0")
    return bytes(int(f"{b:08b}"[::-1], 2) for b in key)


def self_test():
    # FIPS 81's worked example, as every DES implementation's first check quotes it.
    assert des(bytes.fromhex("133457799bbcdff1"), bytes.fromhex("0123456789abcdef")) == bytes.fromhex("85e813540f0ab405")
    # 'a' is 01100001, reversed 10000110.
    assert vnc_key("a") == bytes([0x86, 0, 0, 0, 0, 0, 0, 0])
    assert vnc_key("abcdefghij") == vnc_key("abcdefgh")
    print("self-test passed")


def rgb(hex_colour):
    return tuple(bytes.fromhex(hex_colour.lstrip("#")))


class Vnc:
    """A VNC client: the RFB 3.8 handshake, password authentication, raw pixels, pointer and keys."""

    def __init__(self, port, password):
        self.sock = socket.create_connection(("127.0.0.1", port), timeout=60)
        version = self.read(12)
        if not version.startswith(b"RFB 003."):
            fail(f"not a VNC server on port {port}: {version!r}")
        self.sock.sendall(b"RFB 003.008\n")
        count = self.read(1)[0]
        if count == 0:
            fail(f"the VNC server refused the connection: {self.reason()}")
        offered = list(self.read(count))
        # 1 is None: a screen anyone on the machine could open.
        if offered != [2]:
            fail(f"the VNC server must offer password authentication (2) alone, and offers {offered}")
        self.sock.sendall(bytes([2]))
        self.sock.sendall(des(vnc_key(password), self.read(16)))
        (result,) = struct.unpack(">I", self.read(4))
        self.accepted = result == 0
        if not self.accepted:
            self.sock.close()
            return
        self.sock.sendall(bytes([1]))  # shared: a viewer the person has open stays open
        self.width, self.height = struct.unpack(">HH", self.read(4))
        self.read(16)
        (length,) = struct.unpack(">I", self.read(4))
        self.name = self.read(length).decode(errors="replace")
        # 32 bits a pixel, true colour, little-endian with red in bits 16-23: B, G, R, X in memory.
        self.sock.sendall(struct.pack(">B3xBBBBHHHBBB3x", 0, 32, 24, 0, 1, 255, 255, 255, 16, 8, 0))
        self.sock.sendall(struct.pack(">BxHi", 2, 1, 0))  # raw pixels only
        self.frame = bytearray(self.width * self.height * 4)

    def read(self, n):
        data = bytearray()
        while len(data) < n:
            chunk = self.sock.recv(n - len(data))
            if not chunk:
                fail("the VNC server closed the connection")
            data += chunk
        return bytes(data)

    def reason(self):
        (length,) = struct.unpack(">I", self.read(4))
        return self.read(length).decode(errors="replace")

    def screenshot(self):
        """The whole screen, as one non-incremental update brings it."""
        self.sock.sendall(struct.pack(">BBHHHH", 3, 0, 0, 0, self.width, self.height))
        while True:
            kind = self.read(1)[0]
            if kind == 0:  # FramebufferUpdate
                self.read(1)
                (rects,) = struct.unpack(">H", self.read(2))
                for _ in range(rects):
                    x, y, w, h, encoding = struct.unpack(">HHHHi", self.read(12))
                    if encoding != 0:
                        fail(f"the VNC server sent encoding {encoding}, not the raw pixels asked for")
                    data = self.read(w * h * 4)
                    for row in range(h):
                        at = ((y + row) * self.width + x) * 4
                        self.frame[at : at + w * 4] = data[row * w * 4 : (row + 1) * w * 4]
                return bytes(self.frame)
            if kind == 1:  # SetColourMapEntries
                self.read(1)
                _, count = struct.unpack(">HH", self.read(4))
                self.read(count * 6)
            elif kind == 2:  # Bell
                pass
            elif kind == 3:  # ServerCutText
                self.read(3)
                self.read(struct.unpack(">I", self.read(4))[0])
            else:
                fail(f"unknown message {kind} from the VNC server")

    def pixel(self, frame, x, y):
        at = (y * self.width + x) * 4
        return frame[at + 2], frame[at + 1], frame[at]

    def pointer(self, x, y, buttons=0):
        self.sock.sendall(struct.pack(">BBHH", 5, buttons, x, y))

    def key(self, keysym, down):
        self.sock.sendall(struct.pack(">BBxxI", 4, 1 if down else 0, keysym))


def png(path, width, height, frame):
    """A frame of B, G, R, X pixels as an RGB PNG."""
    pixels = bytearray(width * height * 3)
    pixels[0::3], pixels[1::3], pixels[2::3] = frame[2::4], frame[1::4], frame[0::4]
    stride = width * 3
    raw = b"".join(b"\0" + pixels[row * stride : (row + 1) * stride] for row in range(height))

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    path.write_bytes(
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(raw, 6))
        + chunk(b"IEND", b"")
    )


class Console:
    """`./eqos run desktop --display` in a pseudo-terminal, its lines kept and logged."""

    def __init__(self, log):
        master, slave = os.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
        self.proc = subprocess.Popen(
            [str(ROOT / "eqos"), "run", "desktop", "--display"],
            cwd=ROOT,
            stdin=slave,
            stdout=slave,
            stderr=slave,
            start_new_session=True,
        )
        os.close(slave)
        self.master = master
        self.lines = []
        self.log = log.open("w")
        self.lock = threading.Lock()
        threading.Thread(target=self.pump, daemon=True).start()

    def pump(self):
        pending = b""
        while True:
            try:
                data = os.read(self.master, 65536)
            except OSError:
                break
            if not data:
                break
            pending += data
            *complete, pending = pending.split(b"\n")
            for raw in complete:
                line = re.sub(r"\x1b\[[0-9;?]*[A-Za-z]", "", raw.decode(errors="replace")).strip("\r")
                with self.lock:
                    self.lines.append(line)
                self.log.write(line + "\n")
                self.log.flush()

    def wait_for(self, pattern, timeout, start=0):
        """The first line from `start` on that matches, and its index."""
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            with self.lock:
                lines = self.lines[start:]
            for i, line in enumerate(lines):
                if BOOT_FAIL in line:
                    fail(f"the boot failed: {line}")
                match = re.search(pattern, line)
                if match:
                    return match, start + i
            if self.proc.poll() is not None:
                fail(f"./eqos exited with {self.proc.returncode} before '{pattern}' (log: {self.log.name})")
            time.sleep(0.5)
        fail(f"timed out after {timeout}s waiting for '{pattern}' (log: {self.log.name})")

    def type(self, text):
        os.write(self.master, text.encode())

    def stop(self, port):
        """Ctrl-A X quits QEMU. A container still running then is killed: killing the docker client
        alone would leave it, and the port with it, to the next run."""
        if self.proc.poll() is None:
            self.type("\x01x")
            try:
                self.proc.wait(timeout=30)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait()
        if port is not None:
            left = subprocess.run(
                ["docker", "ps", "-q", "--filter", f"publish={port}"], capture_output=True, text=True
            ).stdout.split()
            if left:
                subprocess.run(["docker", "kill", *left], capture_output=True)
                print(f"  stop    killed the container left on port {port}")


class Checker:
    def __init__(self, vnc, evidence):
        self.vnc = vnc
        self.evidence = evidence
        self.shots = 0

    def expect(self, name, points, timeout):
        """Reads the screen until every point shows its colour, and keeps the picture it passed on."""
        deadline = time.monotonic() + timeout
        while True:
            frame = self.vnc.screenshot()
            wrong = []
            for (x, y), colour, what in points:
                got = self.vnc.pixel(frame, x, y)
                if any(abs(g - w) > TOLERANCE for g, w in zip(got, rgb(colour))):
                    wrong.append(f"{what} at {x},{y}: #{bytes(got).hex()}, not {colour}")
            if not wrong or time.monotonic() > deadline:
                self.shots += 1
                path = self.evidence / f"{self.shots}-{name}.png"
                png(path, self.vnc.width, self.vnc.height, frame)
                if wrong:
                    fail(f"{name}: " + "; ".join(wrong) + f" (screen: {path})")
                print(f"  screen  {name}: {len(points)} points match ({path})")
                return
            time.sleep(0.5)

    def press_and_drag(self, start, end):
        """Presses the left button at `start` and drags to `end`, where it stays down."""
        vnc = self.vnc
        vnc.pointer(*start)
        time.sleep(0.2)
        vnc.pointer(*start, buttons=1)
        # In steps, as a hand moves it, the way forge's screen steps drag.
        for i in range(1, 11):
            t = i / 10
            vnc.pointer(round(start[0] + (end[0] - start[0]) * t), round(start[1] + (end[1] - start[1]) * t), buttons=1)
            time.sleep(0.02)


def out():
    """The out/ ./eqos writes to: in a git worktree, the main checkout's, as ./eqos decides it."""

    def git(what):
        return subprocess.run(
            ["git", "-C", str(ROOT), "rev-parse", "--path-format=absolute", what], capture_output=True, text=True
        ).stdout.strip()

    git_dir, common = git("--git-dir"), git("--git-common-dir")
    if common and git_dir != common and Path(common).name == ".git":
        return Path(common).parent / "out"
    return ROOT / "out"


def outward_address():
    """The host's address on its way out (no packet is sent): one the published port must not be on."""
    probe = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    try:
        probe.connect(("192.0.2.1", 9))
        return probe.getsockname()[0]
    except OSError:
        return None
    finally:
        probe.close()


def main():
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return
    if sys.argv[1:]:
        fail(__doc__)
    self_test()
    evidence = out() / "images" / "desktop" / "vnc"
    evidence.mkdir(parents=True, exist_ok=True)
    for old in evidence.glob("*.png"):
        old.unlink()

    console = Console(evidence / "console.log")
    port = None
    try:
        # Building and assembling come first, and may take long when a package changed.
        match, at = console.wait_for(ADDRESS.pattern, timeout=3600)
        port, password = int(match.group(1)), match.group(2)
        print(f"  vnc     localhost:{port}")
        _, at = console.wait_for(BOOT_OK, timeout=900, start=at)
        print("  boot    EQUANTICOS_BOOT_OK")

        wrong = "x" + password[1:] if password[0] != "x" else "y" + password[1:]
        if Vnc(port, wrong).accepted:
            fail("the VNC server accepted a wrong password")
        print("  vnc     a wrong password is refused")
        address = outward_address()
        if address and not address.startswith("127."):
            try:
                socket.create_connection((address, port), timeout=5).close()
                fail(f"the VNC port answers on {address}, not on the loopback alone")
            except OSError:
                print(f"  vnc     closed on {address}")

        # ./eqos screen finds the boot's password again, from another terminal, once the boot log has
        # buried the lines forge printed.
        again = subprocess.run(
            [str(ROOT / "eqos"), "screen", "--url"],
            capture_output=True,
            text=True,
            env={**os.environ, "EQOS_VNC_PORT": str(port)},
        )
        if again.stdout.strip() != f"vnc://:{password}@localhost:{port}":
            fail(f"./eqos screen --url gave {again.stdout.strip()!r} {again.stderr.strip()!r}, not this boot's address")
        print("  vnc     ./eqos screen --url gives this boot's address")

        vnc = Vnc(port, password)
        if not vnc.accepted:
            fail("the VNC server refused the password forge printed")
        if (vnc.width, vnc.height) != (1280, 800):
            fail(f"the screen is {vnc.width}x{vnc.height}, not 1280x800")
        print(f"  vnc     '{vnc.name}', {vnc.width}x{vnc.height}")
        check = Checker(vnc, evidence)
        check.expect("session", SESSION, timeout=300)
        # The preview arms once the pointer has stayed 150 ms at the edge: the button is let go only
        # once it shows, as a person waits for it, however slow the emulated machine is.
        check.press_and_drag(BAR, LEFT_EDGE)
        check.expect("preview", PREVIEW, timeout=30)
        vnc.pointer(*LEFT_EDGE)
        check.expect("snapped", SNAPPED, timeout=30)
        vnc.key(ESCAPE, True)
        time.sleep(0.05)
        vnc.key(ESCAPE, False)
        check.expect("assist-closed", ASSIST_CLOSED, timeout=30)

        # The root shell on the serial console powers the machine off, and forge returns.
        console.type("systemctl poweroff\r")
        try:
            code = console.proc.wait(timeout=300)
        except subprocess.TimeoutExpired:
            fail(f"the machine did not power off (log: {console.log.name})")
        if code != 0:
            fail(f"./eqos exited with {code} (log: {console.log.name})")
        print(f"PASS  screens and console log in {evidence}")
    finally:
        console.stop(port)


if __name__ == "__main__":
    main()
