import { describe, expect, test } from "bun:test";
import { inflateSync, constants } from "node:zlib";
import { copied, rectangle, wholeScreen } from "../../../src/bench/gateway/desktop.ts";
import { encoded, InstructionReader } from "../../../src/bench/gateway/guacamole.ts";
import { Shaper } from "../../../src/bench/gateway/live/link.ts";
import { printed, terminal, TERMINAL } from "../../../src/bench/gateway/live/terminal.ts";
import { drawn, drawsAt } from "../../../src/bench/gateway/picture.ts";

describe("Guacamole instructions", () => {
  test("a stream cut at any byte gives the same instructions, and a separator inside a value is part of it", () => {
    const stream = Buffer.from(encoded("name", "a,b;c.d") + encoded("audio") + encoded("size", 0, 640, 480));
    const whole = [["name", "a,b;c.d"], ["audio"], ["size", "0", "640", "480"]];
    for (let cut = 0; cut <= stream.length; cut++) {
      const reader = new InstructionReader();
      expect([...reader.feed(stream.subarray(0, cut)), ...reader.feed(stream.subarray(cut))]).toEqual(whole);
    }
  });
});

describe("the part of the screen that frames draw", () => {
  const size = { width: 64, height: 64 };
  const filled = (width: number, colour: number): string[][] => [
    ["rect", "0", "0", "0", String(width), "64"], ["cfill", "14", "0", String(colour), "0", "0", "255"],
  ];

  test("the empty black screen counts for nothing, and half a screen for half", () => {
    expect(drawn([filled(64, 0)], size).covered).toBe(0);
    expect(drawn([filled(64, 0), filled(32, 9)], size).covered).toBe(0.5);
  });

  test("a place on the right edge of a rectangle is outside it", () => {
    expect([31, 32].map((x) => drawsAt(filled(32, 9), { x, y: 0 }))).toEqual([true, false]);
  });
});

test("a whole screen is one ZRLE rectangle of the size asked for, and its zlib data inflates", () => {
  const update = wholeScreen({ width: 700, height: 100 });
  expect([update.readUInt16BE(2), update.readUInt16BE(8), update.readUInt16BE(10), update.readInt32BE(12)]).toEqual([1, 700, 100, 16]);
  const packed = update.subarray(20);
  expect(packed.length).toBe(update.readUInt32BE(16));
  expect(inflateSync(packed, { finishFlush: constants.Z_SYNC_FLUSH }).length).toBeGreaterThan(0);
});

test("a rectangle made on its own continues the zlib stream, and five to sixteen colours are packed in four bits", () => {
  const area = { x: 8, y: 0, width: 5, height: 1 };
  const first = rectangle(() => 0x010203, area, true).subarray(16);
  const later = rectangle((x) => x, area).subarray(16);
  const tiles = inflateSync(Buffer.concat([first, later]), { finishFlush: constants.Z_SYNC_FLUSH });
  const palette = [8, 9, 10, 11, 12].flatMap((blue) => [blue, 0, 0]);
  expect([...tiles]).toEqual([1, 3, 2, 1, 5, ...palette, 0x01, 0x23, 0x40]);
});

test("a piece on a slow link waits for the piece in front of it, and an idle link saves up no rate", () => {
  const shaper = new Shaper({ oneWayMs: 20, bitsPerSecond: 8_000_000 });
  expect([shaper.release(0, 1000), shaper.release(0, 1000), shaper.release(100, 1000)]).toEqual([21, 22, 121]);
});

test("a CopyRect names the new area, its encoding and the old corner", () => {
  const bytes = copied({ x: 1, y: 2, width: 3, height: 4 }, { x: 5, y: 6 });
  expect([0, 2, 4, 6, 8, 10, 12, 14].map((at) => bytes.readUInt16BE(at))).toEqual([1, 2, 3, 4, 0, 1, 5, 6]);
});

test("a terminal that has printed one more line shows the same pixels one line higher", () => {
  const text = printed(26);
  const [before, after] = [terminal(text.slice(0, 25)), terminal(text.slice(1))];
  const places = Array.from({ length: 4000 }, (_, at) => ({ x: TERMINAL.x + at * 7 % TERMINAL.width, y: TERMINAL.y + 16 + at * 11 % (TERMINAL.height - 16) }));
  expect(places.every(({ x, y }) => before(x, y) === after(x, y - 16))).toBe(true);
  expect(new Set(places.map(({ x, y }) => before(x, y))).size).toBe(2);
});
