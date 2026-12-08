"""The terminal finds and sizes xterm without blocking the interface (OS3-R18).

Offscreen Qt with stand-ins for xdotool; test_terminal.py covers a real xterm on an X display.
"""
import os
from pathlib import Path
import sys
import tempfile
import time
import unittest

os.environ.setdefault('QT_QPA_PLATFORM', 'offscreen')
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'display'))
from PySide6.QtCore import QProcess
from PySide6.QtTest import QTest
from PySide6.QtWidgets import QApplication
import terminal

HANGS = '#!/bin/sh\nexec sleep 30\n'
ANSWERS = '#!/bin/sh\necho "$@" >> "$ANIMA_TEST_CALLS"\n[ "$1" = search ] && echo 4242\nsleep 0.2\n'


def settle(predicate, seconds=5):
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        if predicate():
            return True
        QTest.qWait(20)
    return False


class TerminalSizing(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.app = QApplication.instance() or QApplication([])

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        self.calls = self.folder / 'calls'
        os.environ['ANIMA_TEST_CALLS'] = str(self.calls)
        self.original = terminal.XDOTOOL
        self.addCleanup(setattr, terminal, 'XDOTOOL', self.original)
        self.window = terminal.AdminTerminal()
        self.shell = QProcess()
        self.shell.start('sleep', ['30'])
        self.assertTrue(self.shell.waitForStarted())
        self.window.process = self.shell
        self.addCleanup(self.stop)

    def stop(self):
        self.window.process = None
        self.window.finder.stop()
        self.shell.kill()
        self.shell.waitForFinished()

    def tool(self, text):
        path = self.folder / 'xdotool'
        path.write_text(text)
        path.chmod(0o755)
        terminal.XDOTOOL = str(path)

    def test_a_hanging_xdotool_never_blocks_and_is_stopped_at_its_deadline(self):
        self.tool(HANGS)
        started = time.monotonic()
        for _ in range(20):
            self.window.find_xterm_window()
        self.assertLess(time.monotonic() - started, 0.5)
        self.assertIsNotNone(self.window.search)
        self.assertTrue(settle(lambda: self.window.search is None, terminal.XDOTOOL_DEADLINE_MS / 1000 + 2))
        self.assertIsNone(self.window.xterm_window)

    def test_a_missing_xdotool_stops_the_search_without_an_error(self):
        terminal.XDOTOOL = str(self.folder / 'missing')
        self.window.finder.start()
        self.window.find_xterm_window()
        self.assertTrue(settle(lambda: not self.window.finder.isActive()))
        self.assertIsNone(self.window.search)

    def test_the_found_window_gets_the_surface_size_and_resizes_are_merged(self):
        self.tool(ANSWERS)
        self.window.finder.start()
        self.window.find_xterm_window()
        self.assertTrue(settle(lambda: self.window.xterm_window == '4242'))
        for _ in range(10):
            self.window.fit_xterm()
        self.assertTrue(settle(lambda: self.window.sizing is None and not self.window.size_wanted))
        sizes = [line for line in self.calls.read_text().splitlines() if line.startswith('windowsize 4242 ')]
        self.assertTrue(1 <= len(sizes) <= 3, sizes)


if __name__ == '__main__':
    unittest.main()
