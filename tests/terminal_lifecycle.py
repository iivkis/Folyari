"""CI-only Linux PTY tests for the actual terminal runtime."""
import errno
import fcntl
import os
import pty
import re
import select
import signal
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
    def exercise(self, command, *, actions=(), fail_output=False):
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
            step = 0
            search_from = 0
            deadline = time.monotonic() + 10

            def read_available(timeout):
                if not select.select([master], [], [], timeout)[0]:
                    return False
                try:
                    data = os.read(master, 65536)
                except OSError as error:
                    if error.errno != errno.EIO:
                        raise
                    return False
                output.extend(data)
                return bool(data)

            while time.monotonic() < deadline:
                read_available(0.05)
                if step < len(actions):
                    needle, action = actions[step]
                    if needle in output[search_from:]:
                        during = termios.tcgetattr(slave)
                        self.assertFalse(during[3] & termios.ICANON)
                        if isinstance(action, tuple):
                            width, height = action
                            fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", height, width, 0, 0))
                            os.kill(process.pid, signal.SIGWINCH)
                        else:
                            os.write(master, action)
                        step += 1
                        search_from = len(output)
                if process.poll() is not None:
                    while read_available(0):
                        pass
                    break
            self.assertIsNotNone(process.poll(), f"application did not terminate at step {step}/{len(actions)}; output tail: {bytes(output[-1800:])!r}")
            self.assertEqual(step, len(actions), f"input scenario stopped at step {step}")
            self.assertEqual(termios.tcgetattr(slave), before, "terminal modes not restored")
            if not fail_output:
                for sequence in (b"\x1b[?1049h", b"\x1b[?25l", b"\x1b[?1006h", b"\x1b[?1006l", b"\x1b[?25h", b"\x1b[?1049l"):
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
        code, output = self.exercise([APP], actions=((b"LOGIN", b"\x1b"),))
        self.assertEqual(code, 0)
        self.assertIn(b"FOLYARI", output)
        self.assertTrue(any(0x2801 <= ord(ch) <= 0x28ff for ch in output.decode("utf-8", errors="replace")), "Login background has no Braille stars")

    def test_keyboard_login_failure_success_and_resize(self):
        code, output = self.exercise([APP], actions=(
            (b"LOGIN", b"operator\twrong\r"),
            (b"Denied", b"demox\x7f\r"),
            (b"Granted", (42, 20)),
            (b"RESIZE=42x20", b"\x1b"),
            (b"LOGIN", b"\x1b"),
        ))
        self.assertEqual(code, 0)
        self.assertIn(b"Denied", output)
        self.assertIn(b"Granted", output)
        self.assertNotIn(b"wrong", output)
        self.assertNotIn(b"demox", output)

    def test_mouse_login_and_session_return(self):
        code, output = self.exercise([APP], actions=(
            (b"LOGIN", b"\x1b[<0;21;8Moperator\x1b[<0;21;11Mdemo\x1b[<0;21;14M"),
            (b"Granted", b"\x1b"),
            (b"LOGIN", b"\x1b"),
        ))
        self.assertEqual(code, 0)
        self.assertNotIn(b"demo", output)

    def test_atlas_pause_and_session_clearing(self):
        code, output = self.exercise([APP], actions=(
            (b"LOGIN", b"operator\tdemo\r"),
            (b"Granted", b" "),
            (b"PAUSED", b"\x1b"),
            (b"LOGIN", b"\r"),
            (b"Denied", b"\x1b"),
        ))
        self.assertEqual(code, 0)
        self.assertIn(b"STELLAR", output)
        self.assertIn(b"PAUSED", output)
        self.assertNotIn(b"demo", output)

    def test_diagnostics_toggle(self):
        code, output = self.exercise([APP], actions=(
            (b"LOGIN", b"\x1bOR"),
            (b"DIAGNOSTICS", b"\x1bOR"),
            (b"LOGIN", b"\x1b"),
        ))
        self.assertEqual(code, 0)
        self.assertIn(b"FPS:", output)
        self.assertIn(b"Scene:Login", output)
        self.assertIn(b"Zoom:N/A", output)
        self.assertIn(b"Marker:Braille", output)

    def test_over_budget_frame_still_accepts_input(self):
        code, output = self.exercise([PROBE, "slow"], actions=((b"Ready", b"\x1b"),))
        self.assertEqual(code, 0)
        self.assertIn(b"Lifecycle", output)

    def test_atlas_render_diagnostics_and_small_resize(self):
        code, output = self.exercise([APP], actions=(
            (b"LOGIN", b"operator\tdemo\r"),
            (b"Granted", b"\x1bOR"),
            (b"Objects:3", b"\x1bOR"),
            (b"STELLAR", (20, 8)),
            (b"Window", (80, 24)),
            (b"Granted", b"\x1b"),
            (b"LOGIN", b"\x1b"),
        ))
        self.assertEqual(code, 0)
        # SGR can split adjacent text without moving the cursor. Keep cursor
        # movement commands so unrelated text fragments cannot be joined.
        text = re.sub(rb"\x1b\[[0-9;]*m", b"", output)
        for label in (b"Fol", b"Yari", b"Hano-Folyari", b"Scene:Stellar", b"Objects:3", b"Marker:Braille"):
            self.assertIn(label, text)
        self.assertTrue(any(0x2801 <= ord(ch) <= 0x28ff for ch in output.decode("utf-8", errors="replace")))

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
