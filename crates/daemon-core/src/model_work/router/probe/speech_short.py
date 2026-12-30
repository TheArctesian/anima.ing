"""Writes speech_short.pcm, the recording of the probe `speech_short`: "We are on our way home."

A pulse train and noise go through formant resonators. Each value is a formula or a published average of vowel
formants, so the recording has the voice of no person and needs no speech product. Run: python3 speech_short.py
"""

import array
import math
import pathlib
import random
import sys

RATE = 16_000
FRAME = 80  # 5 ms
FORMANTS = {
    "AA": (730, 1090, 2440), "AO": (570, 840, 2410), "EH": (530, 1840, 2480), "ER": (490, 1350, 1690),
    "IY": (270, 2290, 3010), "UH": (440, 1020, 2240), "W": (290, 610, 2150), "R": (330, 1060, 1400),
    "N": (250, 1500, 2500), "M": (250, 1000, 2200),
}
LOUD = {"W": 0.75, "R": 0.75, "N": 0.45, "M": 0.45}
# Each sound with its length in milliseconds. HH is breath with the formants of the next sound.
PHRASE = [
    ("W", 70), ("IY", 120), ("AA", 120), ("R", 70), ("AA", 120), ("N", 70), ("AA", 100), ("ER", 80),
    ("W", 70), ("EH", 90), ("IY", 100), ("HH", 95), ("AO", 90), ("UH", 80), ("M", 120),
]


def frames():
    rows = []
    for index, (sound, length) in enumerate(PHRASE):
        breath = sound == "HH"
        shape = FORMANTS[PHRASE[index + 1][0] if breath else sound]
        voice = 0.0 if breath else LOUD.get(sound, 1.0)
        rows += [(*shape, voice, 0.08 if breath else 0.0)] * (length // 5)
    columns = [smooth([row[k] for row in rows], reach) for k, reach in enumerate((5, 5, 5, 2, 1))]
    return list(zip(*columns))


def smooth(values, reach):
    parts = [values[max(0, i - reach) : i + reach + 1] for i in range(len(values))]
    return [sum(part) / len(part) for part in parts]


class Resonator:
    def __init__(self):
        self.last, self.before = 0.0, 0.0

    def step(self, value, centre, width):
        radius = math.exp(-math.pi * width / RATE)
        a, b = 2 * radius * math.cos(2 * math.pi * centre / RATE), -radius * radius
        self.last, self.before = (1 - a - b) * value + a * self.last + b * self.before, self.last
        return self.last


def pulse(phase):
    if phase < 0.4:
        return math.sin(math.pi * phase / 0.4)
    return -2.2 * math.sin(math.pi * (phase - 0.4) / 0.32) if phase < 0.56 else 0.0


def samples():
    rows, noise = frames(), random.Random(7)
    voice, breath, phase, out = [Resonator() for _ in range(5)], Resonator(), 0.0, []
    count = len(rows) * FRAME
    for n in range(count):
        row, part = divmod(n / FRAME, 1)
        here, after = rows[int(row)], rows[min(int(row) + 1, len(rows) - 1)]
        f1, f2, f3, loud, air = (x * (1 - part) + y * part for x, y in zip(here, after))
        phase = (phase + 130 * (1.12 - 0.3 * n / count) * (1 + 0.01 * math.sin(n / 900)) / RATE) % 1
        value = (pulse(phase) + 0.03 * noise.gauss(0, 1)) * loud
        shape = ((f1, 70), (f2, 90), (f3, 130), (3500, 220), (4500, 300))
        for resonator, (centre, width) in zip(voice, shape):
            value = resonator.step(value, centre, width)
        out.append(value + 0.6 * air * breath.step(noise.gauss(0, 1), 1500, 525))
    peak = max(map(abs, out))
    silence = [0] * (RATE * 15 // 100)
    return array.array("h", silence + [round(20_000 * value / peak) for value in out] + silence)


if __name__ == "__main__":
    recording = samples()
    if sys.byteorder == "big":
        recording.byteswap()
    pathlib.Path(__file__).with_suffix(".pcm").write_bytes(recording.tobytes())
