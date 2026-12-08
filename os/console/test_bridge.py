"""Qt bridge lifecycle against a synthetic asynchronous child process, without sudo."""
import json
import sys
import time
import unittest
from PySide6.QtCore import QCoreApplication, QProcess
from PySide6.QtTest import QTest

from pathlib import Path

from app import Bridge

PUBLISHED = {'operations': json.loads(
    (Path(__file__).resolve().parents[1] / 'tests/console/operations.json').read_text())}

CHILD = r'''
import json, sys, threading, time
lock = threading.Lock()
def answer(request):
    if request['op'] == 'update-download':
        time.sleep(.5)
    with lock:
        expired = request['op'] == 'sign-in-poll'
        print(json.dumps(dict(id=request['id'], ok=not expired, value={}, error='Sign-in expired.' if expired else '')), flush=True)
for line in sys.stdin:
    threading.Thread(target=answer, args=(json.loads(line),)).start()
'''


class BridgeLifecycle(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.app = QCoreApplication.instance() or QCoreApplication([])

    def setUp(self):
        self.bridge = Bridge(attachment=lambda: None)
        self.bridge.telemetry_timer.stop()
        self.answers = []
        self.closed = []
        self.bridge.answer.connect(lambda text: self.answers.append(json.loads(text)))
        self.bridge.closeBrowser.connect(lambda: self.closed.append(True))
        self.process = QProcess()
        self.process.readyReadStandardOutput.connect(lambda: self.bridge.read(self.process))
        self.process.start(sys.executable, ['-u', '-c', CHILD])
        self.assertTrue(self.process.waitForStarted())
        self.bridge.process = self.process
        self.bridge.opened(PUBLISHED)

    def tearDown(self):
        self.process.closeWriteChannel()
        if not self.process.waitForFinished(2000):
            self.process.kill()
            self.process.waitForFinished()
        self.bridge.deleteLater()

    def send(self, identity, op):
        self.bridge.request(json.dumps(dict(id=identity, op=op, args={})))

    def wait_for(self, identity):
        deadline = time.monotonic() + 3
        while time.monotonic() < deadline:
            for answer in self.answers:
                if answer['id'] == identity:
                    return answer
            QTest.qWait(10)
        self.fail('No reply for ' + identity)

    def test_reads_complete_during_mutation_and_cancel_closes_provider(self):
        self.send('download', 'update-download')
        self.send('observe', 'update-status')
        self.send('conflict', 'restart')
        self.assertFalse(self.wait_for('conflict')['ok'])
        self.assertTrue(self.wait_for('observe')['ok'])
        self.assertIn('download', self.bridge.pending)
        self.assertTrue(self.wait_for('download')['ok'])
        self.assertEqual(self.bridge.pending, {})
        self.send('cancel', 'cancel-sign-in')
        self.assertTrue(self.wait_for('cancel')['ok'])
        self.assertEqual(len(self.closed), 1)
        self.bridge.lock()
        self.assertFalse(self.bridge.unlocked)
        self.send('locked', 'status')
        self.assertFalse(self.wait_for('locked')['ok'])

    def test_without_the_published_list_a_read_waits_for_a_change(self):
        self.bridge.reads = frozenset()
        self.send('download', 'update-download')
        self.send('observe', 'update-status')
        self.assertFalse(self.wait_for('observe')['ok'])
        self.assertTrue(self.wait_for('download')['ok'])

    def test_the_status_poll_runs_beside_a_change(self):
        self.send('download', 'update-download')
        self.send('poll', 'status')
        self.assertTrue(self.wait_for('poll')['ok'])
        self.assertIn('download', self.bridge.pending)
        self.assertTrue(self.wait_for('download')['ok'])

    def test_expired_signin_closes_the_qr_and_browser_window(self):
        self.send('expired', 'sign-in-poll')
        self.assertFalse(self.wait_for('expired')['ok'])
        self.assertEqual(len(self.closed), 1)


def frame(rdp, vnc=0):
    return json.dumps({'remoteConnections': {'rdp': rdp, 'vnc': vnc}})


class AutomaticLock(unittest.TestCase):
    """The bridge locks by itself; the clock and the physical record come from the test."""

    @classmethod
    def setUpClass(cls):
        cls.app = QCoreApplication.instance() or QCoreApplication([])

    def setUp(self):
        self.now = 0.0
        self.screen = None
        self.bridge = Bridge(clock=lambda: self.now, attachment=lambda: self.screen)
        self.bridge.telemetry_timer.stop()
        self.bridge.idle.program = '/nonexistent/xprintidle'
        self.locks = []
        self.bridge.locked.connect(lambda: self.locks.append(self.now))

    def tearDown(self):
        self.bridge.lock()
        self.bridge.deleteLater()

    def unlock(self, rdp=0):
        self.bridge.observe(frame(rdp))
        self.bridge.opened(PUBLISHED)
        self.assertTrue(self.bridge.unlocked)

    def test_an_rdp_unlock_locks_when_the_rdp_client_disconnects(self):
        self.unlock(rdp=1)
        self.bridge.observe(frame(1))
        self.assertTrue(self.bridge.unlocked)
        self.bridge.observe(frame(0))
        self.assertFalse(self.bridge.unlocked)
        self.assertEqual(self.bridge.reads, frozenset())
        self.assertEqual(len(self.locks), 1)

    def test_a_physical_screen_that_attaches_while_unlocked_locks(self):
        self.screen = ('boot', 10, 1)
        self.unlock(rdp=1)
        self.bridge.observe(frame(1))
        self.assertTrue(self.bridge.unlocked)
        self.screen = ('boot', 10, 2)
        self.bridge.observe(frame(1))
        self.assertFalse(self.bridge.unlocked)

    def test_idle_time_locks_and_input_holds_it_open(self):
        self.unlock()
        self.now = 590
        self.bridge.input_observed(0.0)
        self.now = 1100
        self.bridge.observe(frame(0))
        self.assertTrue(self.bridge.unlocked)
        self.bridge.input_observed(400.0)
        self.now = 1299
        self.bridge.observe(frame(0))
        self.assertTrue(self.bridge.unlocked)
        self.now = 1300
        self.bridge.observe(frame(0))
        self.assertFalse(self.bridge.unlocked)

    def test_a_failing_idle_probe_does_not_keep_the_console_open(self):
        self.unlock()
        self.bridge.idle.measure()
        deadline = time.monotonic() + 3
        while self.bridge.idle.probe is not None and time.monotonic() < deadline:
            QTest.qWait(10)
        self.assertIsNone(self.bridge.idle.probe)
        self.now = 600
        self.bridge.observe(frame(0))
        self.assertFalse(self.bridge.unlocked)


if __name__ == '__main__':
    unittest.main()
