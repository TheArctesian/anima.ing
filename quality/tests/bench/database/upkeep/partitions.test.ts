import { expect, test } from "bun:test";
import { timesOf } from "../../../../src/bench/database/upkeep/partitions.ts";

test("reads the time of each statement, those over a second too, and no other line", () => {
  expect(timesOf("samples_20261123\nTime: 1.250 ms\n\nTime: 1234.500 ms (00:01.235)\nTime zone\n")).toEqual([1.25, 1234.5]);
});
