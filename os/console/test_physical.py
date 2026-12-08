"""The physical side on an offscreen display, with a viewer that ignores SIGTERM (OS3-R18)."""
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import unittest

CONSOLE = Path(__file__).resolve().parent
# A viewer that ignores SIGTERM, as vncviewer did when one power-off waited 91.6 s for it.
VIEWER = '#!/bin/sh\necho "$@" > "$ANIMA_TEST_VIEWER_ARGUMENTS"\ntrap "" TERM\nwhile :; do sleep 1; done\n'
START = '''
import sys
from pathlib import Path
sys.path.insert(0, sys.argv[1])
import physical
folder = Path(sys.argv[2])
physical.SOCKET = str(folder / 'physical.sock')
physical.RECORD = folder / 'physical.json'
sys.exit(physical.main())
'''


def wait_until(predicate, seconds=10):
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        if predicate():
            return True
        time.sleep(0.05)
    return False


def running(pid):
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    status = Path(f'/proc/{pid}/stat').read_text().split()[2] if Path(f'/proc/{pid}/stat').exists() else 'X'
    return status not in ('Z', 'X')


class PhysicalSide(unittest.TestCase):
    def setUp(self):
        work = tempfile.TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.work = Path(work.name)
        self.folder = self.work / 'anima-console'
        self.folder.mkdir()
        tools = self.work / 'bin'
        tools.mkdir()
        viewer = tools / 'vncviewer'
        viewer.write_text(VIEWER)
        viewer.chmod(0o755)
        self.arguments = self.work / 'arguments'
        environment = dict(os.environ, QT_QPA_PLATFORM='offscreen', PATH=f'{tools}:{os.environ["PATH"]}',
                           ANIMA_TEST_VIEWER_ARGUMENTS=str(self.arguments))
        self.process = subprocess.Popen([sys.executable, '-c', START, str(CONSOLE), str(self.folder)],
                                        env=environment, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        self.addCleanup(self.stop)

    def stop(self):
        if self.process.poll() is None:
            self.process.kill()
            self.process.wait()
        subprocess.run(['pkill', '-KILL', '-f', str(self.work / 'bin' / 'vncviewer')], check=False)

    def record(self):
        try:
            return json.loads((self.folder / 'physical.json').read_text())
        except (OSError, ValueError):
            return None

    def viewer(self):
        found = subprocess.run(['pgrep', '-f', str(self.work / 'bin' / 'vncviewer')],
                               capture_output=True, text=True, check=False).stdout.split()
        return int(found[0]) if found else None

    def test_sigterm_stops_a_viewer_that_ignores_it_at_once(self):
        self.assertTrue(wait_until(self.viewer), 'The viewer did not start')
        viewer = self.viewer()
        self.assertEqual(self.record()['attachment'], 1)
        self.assertIn('-PreferredEncoding=Raw', self.arguments.read_text())
        self.assertIn('-NoJPEG=1', self.arguments.read_text())
        started = time.monotonic()
        self.process.send_signal(signal.SIGTERM)
        self.process.wait(timeout=5)
        self.assertLess(time.monotonic() - started, 3)
        self.assertTrue(wait_until(lambda: not running(viewer), 2), 'The viewer survived SIGTERM')
        self.assertFalse((self.folder / 'physical.json').exists())

    def test_a_new_runtime_folder_gets_the_socket_and_record_again(self):
        self.assertTrue(wait_until(lambda: (self.folder / 'physical.sock').exists() and self.record()))
        first = self.record()
        shutil.rmtree(self.folder)
        self.folder.mkdir()
        self.assertTrue(wait_until(lambda: (self.folder / 'physical.sock').exists() and self.record(), 6),
                        'The socket was not made again')
        # The same physical side and screen: the console must not see a new attachment.
        self.assertEqual(self.record()['attachment'], first['attachment'])
        self.assertEqual(self.record()['pid'], first['pid'])


if __name__ == '__main__':
    unittest.main()
