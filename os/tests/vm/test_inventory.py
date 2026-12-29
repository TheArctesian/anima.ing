"""The transport must distinguish a successful empty list from a broken pipe."""
import os
from pathlib import Path
import subprocess
import unittest


CLIENT = Path(__file__).resolve().parents[2] / 'modules/inventory/client.sh'
MARK = 'ANIMA_INVENTORY_COMPLETE\n'


def read(reply, *args, status=0):
    script = '''
set -euo pipefail
socat() {
    [[ "$*" == "-u UNIX-CONNECT:/run/anima-inventory-containers.sock STDOUT" ]] || return 10
    printf %s "$REPLY"
    return "$STATUS"
}
source "$1" "${@:2}"
'''
    return subprocess.run(['bash', '-c', script, 'test', str(CLIENT), *args],
                          env={'REPLY': reply, 'STATUS': str(status), 'PATH': os.environ['PATH']},
                          capture_output=True, text=True, check=False)


class Inventory(unittest.TestCase):
    def test_complete(self):
        for reply in ['', '{"names":"example"}\n']:
            result = read(reply + MARK, 'containers')
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(result.stdout, reply)

    def test_incomplete(self):
        for reply in ['', '{}\n', MARK + MARK, MARK + '{}\n']:
            self.assertNotEqual(read(reply, 'containers').returncode, 0)
        self.assertNotEqual(read(MARK, 'containers', status=1).returncode, 0)

    def test_closed_queries(self):
        for args in [('inspect',), ('containers', '--all'), ('../containers',)]:
            self.assertEqual(read(MARK, *args).returncode, 64)
