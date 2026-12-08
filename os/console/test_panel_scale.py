"""The console takes its scale from the size of the shared display at run time (OS3-R18)."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

CONSOLE = Path(__file__).resolve().parent
PROBE = '''
import json, sys
sys.path[:0] = [sys.argv[1], sys.argv[2]]
from PySide6.QtWidgets import QApplication
from panel_scale import PanelScale, apply_style_scale
from terminal import AdminTerminal
app = QApplication([])
scale = PanelScale(app)
terminal = AdminTerminal()
terminal.set_scale(scale.value)
print(json.dumps({'scale': scale.value, 'style': terminal.styleSheet()}))
'''


def measure(width, height):
    with tempfile.TemporaryDirectory() as folder:
        config = Path(folder) / 'screens.json'
        config.write_text(json.dumps({'screens': [
            {'name': 'panel', 'x': 0, 'y': 0, 'width': width, 'height': height, 'logicalDpi': 96, 'dpr': 1}]}))
        output = subprocess.run(
            [sys.executable, '-c', PROBE, str(CONSOLE), str(CONSOLE.parent / 'display')],
            env={'QT_QPA_PLATFORM': f'offscreen:configfile={config}', 'PATH': '/usr/bin:/bin',
                 'HOME': folder},
            capture_output=True, text=True, timeout=60, check=True).stdout
    return json.loads(output.splitlines()[-1])


class PanelSize(unittest.TestCase):
    def test_a_4k_panel_zooms_the_console_and_its_terminal_header(self):
        measured = measure(3840, 2160)
        self.assertEqual(measured['scale'], 2.5)
        self.assertIn('font:35px', measured['style'])

    def test_a_rotated_4k_panel_keeps_the_form_canvas(self):
        self.assertEqual(measure(2160, 3840)['scale'], 1.5)

    def test_the_headless_start_size_stays_at_one(self):
        measured = measure(1600, 900)
        self.assertEqual(measured['scale'], 1)
        self.assertIn('font:14px', measured['style'])


if __name__ == '__main__':
    unittest.main()
