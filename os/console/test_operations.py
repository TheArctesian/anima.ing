"""The bridge reads the operation kinds that the session publishes at unlock (OS3-R18)."""
import json
from pathlib import Path
import sys
from types import ModuleType
import unittest
from unittest.mock import MagicMock, patch
from operations import REQUEST_BYTES, framed, reads, request_limit

FIXTURE = Path(__file__).resolve().parents[1] / 'tests/console/operations.json'


class PublishedReads(unittest.TestCase):
    def test_background_and_operator_reads_run_beside_changes(self):
        value = {'operations': json.loads(FIXTURE.read_text())}
        allowed = reads(value)
        self.assertIn('status', allowed)
        self.assertIn('scan', allowed)
        self.assertIn('displays', allowed)
        self.assertNotIn('update-download', allowed)
        self.assertNotIn('restart', allowed)
        self.assertLessEqual({'folder-details', 'folder-files', 'bring-status', 'bring-browse'}, allowed)
        self.assertTrue(allowed.isdisjoint({'folder-create', 'folder-file-remove', 'bring-start'}))

    def test_without_a_valid_list_every_operation_waits_its_turn(self):
        for value in (None, {}, {'operations': None}, {'operations': ['status']}, 'status'):
            self.assertEqual(reads(value), frozenset())
        self.assertEqual(reads({'operations': {'status': 'Background', 'x': 'read', 'y': None}}), {'x'})


def stand_in(name):
    """A module in place of Qt: each name in it is an empty class, and Slot leaves its function."""
    module = ModuleType(name)
    module.__path__ = []
    module.__getattr__ = lambda member: type(member, (), {
        '__init__': lambda self, *args, **named: None, '__call__': lambda self, function: function})
    return module


class Session:
    def __init__(self):
        self.lines = []

    def write(self, line):
        self.lines.append(line)


def opened_bridge():
    names = ['PySide6'] + ['PySide6.' + part for part in (
        'QtCore', 'QtGui', 'QtWebChannel', 'QtWebEngineCore', 'QtWebEngineWidgets', 'QtWidgets')]
    # The windows of the console are not part of a request.
    names += ['input_idle', 'panel_scale', 'physical_control', 'screen', 'session_lock', 'signin', 'terminal']
    with patch.dict(sys.modules, {name: stand_in(name) for name in names}):
        sys.modules.pop('app', None)
        from app import Bridge
    bridge = Bridge.__new__(Bridge)
    bridge.process, bridge.pending, bridge.unlocked = Session(), {}, True
    bridge.reads, bridge.request_bytes = frozenset(), REQUEST_BYTES
    bridge.errors = []
    bridge.emit_error = lambda identity, message: bridge.errors.append((identity, message))
    return bridge


def request_of(size, identity='start'):
    """A request that is one line of `size` bytes."""
    request = {'id': identity, 'op': 'bring-start', 'args': {'skip': ''}}
    request['args']['skip'] = 'a' * (size - len(framed(request, size)))
    return request


class OneRequest(unittest.TestCase):
    def test_the_line_may_be_as_long_as_the_session_reads_and_no_longer(self):
        self.assertEqual(len(framed(request_of(REQUEST_BYTES), REQUEST_BYTES)), REQUEST_BYTES)
        self.assertIsNone(framed(request_of(REQUEST_BYTES + 1), REQUEST_BYTES))

    def test_a_letter_costs_its_own_bytes(self):
        name = 'Фото写真'
        line = framed({'path': name}, REQUEST_BYTES)
        self.assertIn(name.encode(), line)
        self.assertEqual(json.loads(line), {'path': name})

    def test_the_session_publishes_the_limit(self):
        self.assertEqual(request_limit({'requestBytes': 9}), 9)
        for value in (None, {}, {'requestBytes': None}, {'requestBytes': True}, {'requestBytes': 0}):
            self.assertEqual(request_limit(value), REQUEST_BYTES)

    def test_a_request_that_is_too_long_is_refused_and_the_next_one_goes(self):
        bridge = opened_bridge()
        session = bridge.process
        bridge.request(json.dumps(request_of(REQUEST_BYTES + 1)))
        self.assertEqual(bridge.errors, [('start', 'This is too much for one request. Choose fewer parts.')])
        self.assertEqual((session.lines, bridge.pending), ([], {}))
        bridge.request(json.dumps(request_of(REQUEST_BYTES)))
        self.assertEqual([len(line) for line in session.lines], [REQUEST_BYTES])
        self.assertEqual(bridge.pending, {'start': 'bring-start'})
        self.assertIs(bridge.process, session)

    def test_an_unlock_sets_the_limit_of_its_session(self):
        bridge = opened_bridge()
        bridge.auto_lock = bridge.idle = bridge.clock = bridge.attachment = MagicMock()
        bridge.remote = None
        bridge.opened({'operations': {}, 'requestBytes': 99})
        self.assertEqual(bridge.request_bytes, 99)

    def test_half_a_letter_is_refused_under_its_own_name(self):
        bridge = opened_bridge()
        bridge.request('{"id":"move","op":"folder-move-file","args":{"to":"\\ud800"}}')
        self.assertEqual(bridge.errors, [('move', 'Invalid local request.')])
        self.assertEqual((bridge.process.lines, bridge.pending), ([], {}))


if __name__ == '__main__':
    unittest.main()
