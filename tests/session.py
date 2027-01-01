"""Run the CLI and error fixtures in disposable Linux pseudoterminals."""
import os
import pathlib
import pty
import select
import signal
import subprocess
import sys
import termios
import time


def check(target, mode):
    master, slave = pty.openpty()
    termios.tcsetwinsize(slave, (24, 88))
    original = termios.tcgetattr(slave)
    demo = mode in ("demo", "interrupt")
    command = (
        [target / "cellforge-cli", "demo", "--rgb", "--fps", "30"]
        if demo else [target / "examples/restore", mode]
    )
    proc = subprocess.Popen(
        command, stdin=slave, stdout=slave, stderr=slave, start_new_session=True
    )
    stream = bytearray()

    def expect(pattern, key=None):
        start = len(stream)
        if key:
            os.write(master, key)
        deadline = time.monotonic() + 4
        while pattern not in stream[start:]:
            left = deadline - time.monotonic()
            if left <= 0 or not select.select([master], [], [], left)[0]:
                raise AssertionError((pattern, stream[-160:]))
            stream.extend(os.read(master, 65536))

    try:
        if mode == "interrupt":
            expect(b"Forge beyond")
            os.write(master, b"\x03")
        elif demo:
            expect(b"Forge beyond")
            for key, pattern in [
                (b"2", b"Open dialog"),
                (b"\t\r", b"Enter or Esc"),
                (b"\x1b", b"Open dialog"),
                (b"\t\t\rqAda", b"qAda"),
                (b"\r3", b"Speed"),
                (b"\x1b[B", b"2"),
                (b"4", b"Aurora"),
                (b"\r", b"Ember"),
                (b"5", b"CPU only"),
                (b"\r", b"."),
                (b"\x1b[<0;85;3M", b"Switch page"),
            ]:
                expect(pattern, key)
            for size in [(1, 1), (11, 40), (12, 40), (13, 41), (17, 55), (18, 56), (24, 80), (40, 120), (50, 160), (24, 88)]:
                termios.tcsetwinsize(slave, size)
                proc.send_signal(signal.SIGWINCH)
                expect(b"\x1b[2J")
            os.write(master, b"q")
        expect(b"?1049l")
        code = proc.wait(timeout=4)
        assert (code == 0) == demo
        assert termios.tcgetattr(slave) == original
        for seq in [b"?1049h", b"?25h", b"?1000l"]:
            assert seq in stream
        print(mode, "restored")
    finally:
        if proc.poll() is None:
            proc.kill()
            proc.wait()
        os.close(master)
        os.close(slave)


if __name__ == "__main__":
    for scenario in ["error", "panic", "interrupt", "demo"]:
        check(pathlib.Path(sys.argv[1]), scenario)
