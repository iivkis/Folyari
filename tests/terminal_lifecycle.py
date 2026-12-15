"""CI-only Linux PTY tests for the actual terminal runtime."""
import errno
import fcntl
import os
import pty
import select
import struct
import subprocess
import termios
import time
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
APP = ROOT / "target/debug/folyari"
PROBE = ROOT / "target/debug/examples/lifecycle_probe"


class TerminalLifecycle(unittest.TestCase):
    def exercise(self, command, *, escape=False, fail_output=False):
        master, slave = pty.openpty()
        process = None
        full = None
        try:
            fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 24, 80, 0, 0))
            before = termios.tcgetattr(slave)
            if fail_output:
                full = open("/dev/full", "wb", buffering=0)
            process = subprocess.Popen(
                command,
                stdin=slave,
                stdout=full if full is not None else slave,
                stderr=slave,
                env={**os.environ, "TERM": "xterm-256color"},
                cwd=ROOT,
            )
            output = bytearray()
            sent = False
            deadline = time.monotonic() + 10
            while time.monotonic() < deadline:
                if select.select([master], [], [], 0.05)[0]:
                    try:
                        output.extend(os.read(master, 65536))
                    except OSError as error:
                        if error.errno != errno.EIO:
                            raise
                if escape and not sent and b"FOLYARI" in output:
                    during = termios.tcgetattr(slave)
                    self.assertFalse(during[3] & termios.ICANON)
                    os.write(master, b"\x1b")
                    sent = True
                if process.poll() is not None:
                    while select.select([master], [], [], 0)[0]:
                        output.extend(os.read(master, 65536))
                    break
            self.assertIsNotNone(process.poll(), "application did not terminate")
            self.assertEqual(termios.tcgetattr(slave), before, "terminal modes not restored")
            if escape:
                self.assertTrue(sent, "demo screen was not rendered")
            if not fail_output:
                for sequence in (b"\x1b[?1049h", b"\x1b[?25l", b"\x1b[?25h", b"\x1b[?1049l"):
                    self.assertIn(sequence, output)
            return process.returncode, bytes(output)
        finally:
            if process is not None and process.poll() is None:
                process.kill()
                process.wait()
            if full is not None:
                full.close()
            os.close(master)
            os.close(slave)

    def test_demo_exit(self):
        code, output = self.exercise([APP], escape=True)
        self.assertEqual(code, 0)
        self.assertIn(b"FOLYARI", output)

    def test_update_error(self):
        code, output = self.exercise([PROBE, "error"])
        self.assertNotEqual(code, 0)
        self.assertIn(b"synthetic update error", output)

    def test_unwinding_panic(self):
        code, output = self.exercise([PROBE, "panic"])
        self.assertNotEqual(code, 0)
        self.assertIn(b"synthetic update panic", output)

    def test_partial_initialization_failure(self):
        code, _ = self.exercise([PROBE], fail_output=True)
        self.assertNotEqual(code, 0)


if __name__ == "__main__":
    unittest.main()
