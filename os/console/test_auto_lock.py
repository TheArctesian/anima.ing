"""The shared console locks by itself (OS3-R18); pure policy, time given by the test."""
import unittest
from auto_lock import IDLE_LIMIT_SECONDS, AutoLock, remote_count

SCREEN = ('boot', 42, 1)


class IdleTime(unittest.TestCase):
    def test_no_input_for_the_limit_locks_and_input_keeps_it_open(self):
        policy = AutoLock(idle_limit=600)
        policy.unlocked(1000, remote=0, attachment=SCREEN)
        self.assertFalse(policy.idle(1599))
        self.assertFalse(policy.input(1500, idle_seconds=0))
        self.assertFalse(policy.idle(2099))
        self.assertTrue(policy.idle(2100))

    def test_input_seen_by_the_display_counts_from_when_it_happened(self):
        policy = AutoLock(idle_limit=600)
        policy.unlocked(0, remote=0, attachment=None)
        self.assertFalse(policy.input(900, idle_seconds=400))
        self.assertTrue(policy.input(1200, idle_seconds=700))

    def test_a_probe_that_reports_nothing_still_locks(self):
        policy = AutoLock()
        policy.unlocked(0, remote=None, attachment=None)
        self.assertTrue(policy.idle(IDLE_LIMIT_SECONDS))

    def test_a_negative_idle_time_is_not_input(self):
        policy = AutoLock(idle_limit=10)
        policy.unlocked(0, remote=0, attachment=None)
        self.assertTrue(policy.input(10, idle_seconds=-100))

    def test_a_locked_console_never_asks_to_lock(self):
        policy = AutoLock(idle_limit=1)
        self.assertFalse(policy.idle(100))
        policy.unlocked(0, remote=1, attachment=SCREEN)
        policy.locked()
        self.assertFalse(policy.idle(100))
        self.assertFalse(policy.remote(0))
        self.assertFalse(policy.physical(('boot', 43, 1)))


class RemoteViewers(unittest.TestCase):
    def test_an_unlock_over_rdp_locks_when_the_last_viewer_leaves(self):
        policy = AutoLock()
        policy.unlocked(0, remote=1, attachment=SCREEN)
        self.assertFalse(policy.remote(2))
        self.assertFalse(policy.remote(1))
        self.assertTrue(policy.remote(0))

    def test_a_viewer_that_joins_and_leaves_a_local_unlock_locks_it(self):
        policy = AutoLock()
        policy.unlocked(0, remote=0, attachment=SCREEN)
        self.assertFalse(policy.remote(0))
        self.assertFalse(policy.remote(1))
        self.assertTrue(policy.remote(0))

    def test_an_unknown_count_changes_nothing(self):
        policy = AutoLock()
        policy.unlocked(0, remote=1, attachment=SCREEN)
        self.assertFalse(policy.remote(None))
        self.assertTrue(policy.remote(0))

    def test_the_count_comes_only_from_valid_rdp_and_vnc_numbers(self):
        self.assertEqual(remote_count({'remoteConnections': {'rdp': 1, 'vnc': 2}}), 3)
        self.assertEqual(remote_count({'remoteConnections': {'rdp': 0, 'vnc': 0}}), 0)
        for sample in (None, [], {}, {'remoteConnections': None}, {'remoteConnections': {'rdp': 1}},
                       {'remoteConnections': {'rdp': True, 'vnc': 0}},
                       {'remoteConnections': {'rdp': -1, 'vnc': 0}},
                       {'remoteConnections': {'rdp': 2**32, 'vnc': 0}},
                       {'remoteConnections': {'rdp': 1.0, 'vnc': 0}}):
            self.assertIsNone(remote_count(sample), sample)


class PhysicalViewer(unittest.TestCase):
    def test_a_screen_that_attaches_while_unlocked_locks(self):
        policy = AutoLock()
        policy.unlocked(0, remote=1, attachment=SCREEN)
        self.assertFalse(policy.physical(SCREEN))
        self.assertTrue(policy.physical(('boot', 42, 2)))

    def test_a_first_screen_after_a_headless_unlock_locks(self):
        policy = AutoLock()
        policy.unlocked(0, remote=1, attachment=None)
        self.assertFalse(policy.physical(None))
        self.assertTrue(policy.physical(SCREEN))

    def test_a_restarted_physical_side_locks(self):
        policy = AutoLock()
        policy.unlocked(0, remote=0, attachment=SCREEN)
        self.assertFalse(policy.physical(None))
        self.assertTrue(policy.physical(('boot', 77, 1)))


if __name__ == '__main__':
    unittest.main()
