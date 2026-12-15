import { describe, expect, test } from "bun:test";
import { summarise } from "../../src/bench/samples.ts";

describe("summarise", () => {
  test("gives the median, the range, the p95 and the spread of the runs", () => {
    const summary = summarise([12, 10, 14, 11, 13]);
    expect(summary).toMatchObject({ n: 5, median: 12, min: 10, max: 14 });
    expect(summary.p95).toBeCloseTo(13.8);
    expect(summary.spread).toBeCloseTo(4 / 12);
  });

  test("takes the mean of the two middle runs when the count is even", () => {
    expect(summarise([1, 2, 3, 4]).median).toBe(2.5);
  });

  test("gives a spread of 0 when the median is 0", () => {
    expect(summarise([0, 0, 0]).spread).toBe(0);
  });
});
