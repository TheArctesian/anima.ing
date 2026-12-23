import { describe, expect, test } from "bun:test";
import { inflateSync, constants } from "node:zlib";
import { wholeScreen } from "../../../src/bench/gateway/desktop.ts";
import { encoded, InstructionReader } from "../../../src/bench/gateway/guacamole.ts";
import { drawn } from "../../../src/bench/gateway/picture.ts";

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
});

test("a whole screen is one ZRLE rectangle of the size asked for, and its zlib data inflates", () => {
  const update = wholeScreen({ width: 700, height: 100 });
  expect([update.readUInt16BE(2), update.readUInt16BE(8), update.readUInt16BE(10), update.readInt32BE(12)]).toEqual([1, 700, 100, 16]);
  const packed = update.subarray(20);
  expect(packed.length).toBe(update.readUInt32BE(16));
  expect(inflateSync(packed, { finishFlush: constants.Z_SYNC_FLUSH }).length).toBeGreaterThan(0);
});
