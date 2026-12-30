import { describe, expect, test } from "bun:test";
import { planOf } from "../../../../src/bench/database/upkeep/plan.ts";

describe("planOf", () => {
  const scan = (table: string, rows: number, removed = 0) =>
    ({ "Node Type": "Seq Scan", "Relation Name": table, "Actual Rows": rows, "Actual Loops": 1, "Rows Removed by Filter": removed });
  const explained = (plans: unknown[]): string =>
    JSON.stringify([{ Plan: { "Node Type": "ModifyTable", "Actual Rows": 0, "Actual Loops": 1, "Shared Hit Blocks": 3, "Shared Read Blocks": 4, Plans: plans }, "Execution Time": 12.5 }]);

  test("tells the rows that go from the rows that a scan looked at", () => {
    expect(planOf(explained([scan("minute", 20, 80)]))).toEqual({
      ms: 12.5, returned: 0, deleted: 20, read: 100, pages: 7, pagesFromDisk: 4, scans: { "Seq Scan of minute": 1 },
    });
  });
  test("counts the scans of all day partitions as one kind", () => {
    const join = { "Node Type": "Hash Join", "Actual Rows": 0, "Actual Loops": 1, Plans: [scan("samples_20261201", 5), scan("samples_20261202", 6), scan("series", 2)] };
    const plan = planOf(explained([join]));
    expect(plan.scans).toEqual({ "Seq Scan of samples": 2, "Seq Scan of series": 1 });
    expect([plan.deleted, plan.read]).toEqual([0, 13]);
  });
});
