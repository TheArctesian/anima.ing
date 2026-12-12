"""The console and installer scale for real panel sizes (OS3-R18)."""
import pathlib
import tempfile
import unittest
from scale import kernel_size, scale_for, scaled_pixels


class Scale(unittest.TestCase):
    def test_a_4k_panel_scales_and_a_rotation_keeps_the_form_canvas(self):
        self.assertEqual(scale_for(3840, 2160), 2.5)
        self.assertEqual(scale_for(2160, 3840), 1.5)
        self.assertEqual(scale_for(2560, 1600), 2)

    def test_the_headless_start_size_and_small_panels_stay_at_one(self):
        for width, height in ((1600, 900), (1024, 768), (800, 1280), (1, 1)):
            self.assertEqual(scale_for(width, height), 1)

    def test_the_scale_never_passes_three(self):
        self.assertEqual(scale_for(7680, 4320), 3)

    def test_pixel_lengths_follow_the_scale_and_other_numbers_do_not(self):
        style = 'QWidget{font:14px "IBM Plex Sans";padding:8px 14px;border:1px solid #353941;}#a2px{width:2.5px}'
        self.assertEqual(
            scaled_pixels(style, 2),
            'QWidget{font:28px "IBM Plex Sans";padding:16px 28px;border:2px solid #353941;}#a2px{width:5px}')
        self.assertEqual(scaled_pixels(style, 1), style)

    def test_the_kernel_reports_the_preferred_mode_of_the_first_connected_panel(self):
        with tempfile.TemporaryDirectory() as root:
            for name, status, modes in (('card0-DP-1', 'disconnected', '1920x1080\n'),
                                        ('card0-HDMI-A-1', 'connected', '3840x2160\n1920x1080\n'),
                                        ('card1-eDP-1', 'connected', '')):
                folder = pathlib.Path(root, name)
                folder.mkdir()
                (folder / 'status').write_text(status + '\n')
                (folder / 'modes').write_text(modes)
            self.assertEqual(kernel_size(root), (3840, 2160))

    def test_no_connected_panel_gives_no_kernel_size(self):
        with tempfile.TemporaryDirectory() as root:
            folder = pathlib.Path(root, 'card0-eDP-1')
            folder.mkdir()
            (folder / 'status').write_text('connected\n')
            (folder / 'modes').write_text('')
            self.assertIsNone(kernel_size(root))
            self.assertIsNone(kernel_size(pathlib.Path(root, 'missing')))


if __name__ == '__main__':
    unittest.main()
