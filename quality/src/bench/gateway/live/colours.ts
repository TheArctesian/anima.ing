// What changes on the desktop of a live session: a page of text with smooth edges, a desktop of windows, and frames of a video (pure).
// The same arguments always give the same pixels.
import { grain, type Colours } from "../desktop.ts";

const LINE = 18;
const LETTER = 8;
const LETTERS = 64;
const PAPER = [0xf7, 0xf7, 0xf4] as const;
const INK = [0x20, 0x24, 0x28] as const;

type Shade = readonly [number, number, number];

const rgb = ([red, green, blue]: Shade): number => Math.round(red) << 16 | Math.round(green) << 8 | Math.round(blue);

/** `part` eighths of `ink` on `paper`: the edge of a letter. */
function mixed(paper: Shade, ink: Shade, part: number): number {
  const of = (at: 0 | 1 | 2): number => paper[at] + (ink[at] - paper[at]) * part / 8;
  return rgb([of(0), of(1), of(2)]);
}

const TEXT_COLOURS = Array.from({ length: 9 }, (_, part) => mixed(PAPER, INK, part));

/** How dark one pixel of a letter is, from 0 to 8. */
function inkAt(letter: number, x: number, y: number): number {
  if (y < 3 || y > 14 || x === 7) return 0;
  const shape = grain(letter * 8 + x, y);
  return shape < 130 ? 0 : shape < 200 ? 8 : shape % 7 + 1;
}

/** The letter in one cell of an endless text, or -1 between words and after the end of a line. */
function letterAt(column: number, line: number): number {
  if (column >= 40 + grain(line, 7) % 150 || grain(column, line) < 40) return -1;
  return grain(column, line) % LETTERS;
}

/** The darkness of a pixel of the text whose line 0 starts at the top. */
function textAt(x: number, y: number): number {
  const letter = letterAt(Math.floor(x / LETTER), Math.floor(y / LINE));
  return letter === -1 ? 0 : inkAt(letter, x % LETTER, y % LINE);
}

/** A window of text whose corner is (`left`, `top`), scrolled down by `lines`. */
export const page = (left: number, top: number, lines: number): Colours =>
  (x, y) => TEXT_COLOURS[textAt(x - left, y - top + lines * LINE)] ?? 0;

/** One letter in its cell of 8 by 16, at the corner (`left`, `top`). */
export const typedLetter = (left: number, top: number, letter: number): Colours =>
  (x, y) => TEXT_COLOURS[inkAt(letter % LETTERS, x - left, y - top)] ?? 0;

/** A desktop of four windows, each with a bar, small icons at its side, and text on shaded paper: more than 256 colours, no photograph. */
export function workspace(which: number): Colours {
  const tint = which * 24;
  return (x, y) => {
    const [left, top] = [x % 960, y % 540];
    if (left < 12 || top < 12) return rgb([30 + tint + y / 20, 60 + y / 12, 110 - tint + y / 15]);
    if (top < 44) return rgb([200 - tint + top, 206 - top / 2, 214 + top / 2]);
    if (left < 60) {
      const icon = Math.floor(top / 48);
      const [inX, inY] = [left - 12, top % 48];
      if (inX < 8 || inX >= 40 || inY < 8 || inY >= 40) return rgb([225 - tint, 228, 232]);
      return rgb([40 + inX * 3 + icon * 6, 90 + inY * 3, 60 + (inX + inY) * 2 + tint]);
    }
    const paper: Shade = [252 - tint / 4 - top / 30, 250 - top / 40, 246 - top / 25];
    return mixed(paper, INK, textAt(left - 60, top - 44 + (which * 40 + Math.floor(x / 960) * 90 + Math.floor(y / 540) * 170) * LINE));
  };
}

/** Upright stripes of 40 pixels in two colours, which change places with `which`. */
export const stripes = (which: number): Colours => (x) => (Math.floor(x / 40) + which) % 2 === 0 ? 0xc80000 : 0x0000c8;

/** One frame of a video that fills the screen: smooth colours that move, with the grain of a camera. */
export function videoFrame(frame: number): Colours {
  const moved = frame * 40;
  return (x, y) => {
    const noise = grain(x + moved, y) >> 4;
    return rgb([
      120 + 100 * Math.sin((x + moved) / 90) + noise,
      110 + 90 * Math.sin((y + moved) / 70) + noise,
      130 + 80 * Math.sin((x + y - moved) / 110) + noise,
    ]);
  };
}
