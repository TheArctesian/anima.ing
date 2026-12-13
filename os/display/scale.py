"""Keep installer and console controls readable without shrinking the usable form viewport."""
import math
import pathlib
import re
import subprocess

PIXELS = re.compile(r'(?<![\w.])(\d+(?:\.\d+)?)px\b')


def scale_for(width, height):
    # A quarter-step scale retains at least the 1280×800 logical form canvas.
    return max(1, min(3, math.floor(min(width / 1280, height / 800) * 4) / 4))


def scaled_pixels(style, scale):
    """A Qt style sheet with each pixel length multiplied by the scale."""
    return PIXELS.sub(lambda match: f'{round(float(match[1]) * scale, 2):g}px', style)


def kernel_size(root='/sys/class/drm'):
    """The preferred mode of the first connected panel that the kernel reports, or None."""
    for status in sorted(pathlib.Path(root).glob('card*-*/status')):
        try:
            if status.read_text().strip() != 'connected':
                continue
            preferred = (status.parent / 'modes').read_text().split()
        except OSError:
            continue
        mode = re.fullmatch(r'(\d+)x(\d+)', preferred[0]) if preferred else None
        if mode:
            return int(mode[1]), int(mode[2])
    return None


def xrandr_size():
    """The size of the primary output, or the first connected one, or None when xrandr fails."""
    try:
        text = subprocess.check_output(['xrandr', '--query'], text=True, timeout=5)
    except (OSError, subprocess.SubprocessError):
        return None
    screens = re.findall(r'^\S+ connected( primary)? (\d+)x(\d+)\+\d+\+\d+', text, re.M)
    if not screens:
        return None
    primary = next((screen for screen in screens if screen[0]), screens[0])
    return int(primary[1]), int(primary[2])


def main():
    # Without xrandr a 4K panel would get scale 1; the kernel's preferred mode is the next best size.
    size = xrandr_size() or kernel_size()
    print(scale_for(*size) if size else 1)


if __name__ == '__main__':
    main()
