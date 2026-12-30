// A desktop as a VNC device sends it: a whole screen of windows with text, flat areas and a photograph, in ZRLE (RFC 6143 Section 7.7.6).
// The same size always gives the same pixels.
import { constants, deflateRawSync, deflateSync } from "node:zlib";

const TILE = 64;
const ZRLE = 16;
const COPY_RECT = 1;
const WALL = 0x2b4a6f;
const PAPER = 0xf7f7f4;
const INK = 0x202428;
const BAR = 0xd8dce2;

export interface Size {
  width: number;
  height: number;
}

export interface Place {
  x: number;
  y: number;
}

/** The colour (0xRRGGBB) of one pixel of the screen. */
export type Colours = (x: number, y: number) => number;

/** A repeatable number from 0 to 255 for one place. */
export function grain(x: number, y: number): number {
  const mixed = Math.imul(x * 73_856_093 ^ y * 19_349_663, 0x9e3779b1);
  return (mixed >>> 13) & 0xff;
}

/** The colour (0xRRGGBB) of one pixel. The screen is a grid of windows of 640 by 480, and each third one shows a photograph. */
export function colourAt(x: number, y: number): number {
  const [column, row] = [Math.floor(x / 640), Math.floor(y / 480)];
  const [left, top] = [x % 640, y % 480];
  if (left < 16 || top < 16) return WALL;
  if (top < 44) return BAR;
  if ((column + row) % 3 === 2) {
    const noise = grain(x, y) >> 4;
    const red = Math.floor(120 + 100 * Math.sin(left / 90)) + noise;
    const green = Math.floor(110 + 90 * Math.sin(top / 70)) + noise;
    const blue = Math.floor(130 + 80 * Math.sin((left + top) / 110)) + noise;
    return red << 16 | green << 8 | blue;
  }
  const inLine = top % 18 < 11 && left > 32 && left < 200 + grain(column, y - top % 18) * 1.6;
  const inWord = grain(left >> 3, Math.floor(y / 18)) > 40;
  return inLine && inWord && grain(x >> 1, y >> 1) > 140 ? INK : PAPER;
}

/** One tile: one colour, a packed palette of two to sixteen colours, or raw pixels, as a server chooses them. */
function tile(colours: Colours, { x: left, y: top, width, height }: Place & Size): Buffer {
  const pixels = new Uint32Array(width * height);
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) pixels[y * width + x] = colours(left + x, top + y);
  const palette = [...new Set(pixels)];
  const bytesOf = (colour: number): number[] => [colour & 0xff, colour >> 8 & 0xff, colour >> 16];
  if (palette.length === 1) return Buffer.from([1, ...bytesOf(palette[0] ?? 0)]);
  if (palette.length > 16) {
    const raw = Buffer.alloc(1 + pixels.length * 3);
    pixels.forEach((colour, at) => raw.writeUIntLE(colour, 1 + at * 3, 3));
    return raw;
  }
  const bits = palette.length === 2 ? 1 : palette.length <= 4 ? 2 : 4;
  const rowBytes = Math.ceil(width * bits / 8);
  const packed = Buffer.alloc(rowBytes * height);
  pixels.forEach((colour, at) => {
    const x = at % width;
    const byte = Math.floor(at / width) * rowBytes + Math.floor(x * bits / 8);
    packed[byte] = (packed[byte] ?? 0) | palette.indexOf(colour) << 8 - bits - x * bits % 8;
  });
  return Buffer.concat([Buffer.from([palette.length, ...palette.flatMap(bytesOf)]), packed]);
}

/**
 * One ZRLE rectangle of `colours`. Only the first of a session starts the zlib stream. Each later one is whole blocks that refer to
 * nothing before them, so it can be made before the clock starts and sent at any point of the stream.
 */
export function rectangle(colours: Colours, area: Place & Size, first = false): Buffer {
  const tiles: Buffer[] = [];
  for (let top = 0; top < area.height; top += TILE) {
    for (let left = 0; left < area.width; left += TILE) {
      tiles.push(tile(colours, { x: area.x + left, y: area.y + top, width: Math.min(TILE, area.width - left), height: Math.min(TILE, area.height - top) }));
    }
  }
  const packed = (first ? deflateSync : deflateRawSync)(Buffer.concat(tiles), { finishFlush: constants.Z_SYNC_FLUSH });
  const head = Buffer.alloc(16);
  [area.x, area.y, area.width, area.height].forEach((value, at) => head.writeUInt16BE(value, at * 2));
  head.writeInt32BE(ZRLE, 8);
  head.writeUInt32BE(packed.length, 12);
  return Buffer.concat([head, packed]);
}

/** A `CopyRect` (RFC 6143 Section 7.7.2): the device's pixels at `from` are now in `area` too. */
export function copied(area: Place & Size, from: Place): Buffer {
  const bytes = Buffer.alloc(16);
  [area.x, area.y, area.width, area.height].forEach((value, at) => bytes.writeUInt16BE(value, at * 2));
  bytes.writeInt32BE(COPY_RECT, 8);
  bytes.writeUInt16BE(from.x, 12);
  bytes.writeUInt16BE(from.y, 14);
  return bytes;
}

/** A `FramebufferUpdate` with these rectangles. */
export function update(rectangles: Buffer[]): Buffer {
  const head = Buffer.alloc(4);
  head.writeUInt16BE(rectangles.length, 2);
  return Buffer.concat([head, ...rectangles]);
}

/** An update with the whole screen as one rectangle, the first of its zlib stream. */
export const wholeScreen = (size: Size): Buffer => update([rectangle(colourAt, { x: 0, y: 0, ...size }, true)]);
