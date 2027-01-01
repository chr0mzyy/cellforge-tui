"""Exercise the release binary in a Linux PTY without logging live data."""
import os
import pty
import select
import signal
import subprocess
import sys
import termios
import time


def check(args, key):
    master, slave = pty.openpty()
    termios.tcsetwinsize(slave, (40, 120))
    original = termios.tcgetattr(slave)
    proc = subprocess.Popen([sys.argv[1], *args], stdin=slave, stdout=slave,
                            stderr=slave, start_new_session=True)

    def expect(pattern):
        data = bytearray()
        end = time.monotonic() + 6
        while pattern not in data:
            if not select.select([master], [], [], max(0, end - time.monotonic()))[0]:
                raise AssertionError(pattern)
            data.extend(os.read(master, 65536))

    try:
        expect(b"DEMO" if args else b"LIVE")
        if not args:
            expect(b"Load")
        for size in [(11, 39), (12, 40), (24, 80), (50, 160)]:
            termios.tcsetwinsize(slave, size)
            proc.send_signal(signal.SIGWINCH)
            expect(b"Resize" if size[0] == 11 else b"CellForge Monitor")
        os.write(master, b"/q")
        expect(b"Find:")
        if key == b"q":
            os.write(master, b"\x1b")
            expect(b"Find ")
        os.write(master, key)
        expect(b"?1049l")
        assert proc.wait(timeout=4) == 0
        assert termios.tcgetattr(slave) == original
    finally:
        if proc.poll() is None:
            proc.kill()
            proc.wait()
        os.close(master)
        os.close(slave)


check(["--demo", "--reduced-motion", "--ascii"], b"q")
check([], b"\x03")
print("Demo and live sessions restored")
