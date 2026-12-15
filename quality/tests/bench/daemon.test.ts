import { describe, expect, test } from "bun:test";
import { countByRoute, routeOf } from "../../src/bench/daemon/counting-proxy.ts";
import { busiestThreads, deltaByName, parseStat, parseStatus } from "../../src/bench/daemon/proc-stats.ts";

describe("proc status and stat", () => {
  test("the name and the voluntary switches come from the status text", () => {
    const text = "Name:\ttokio-rt-worker\nState:\tS (sleeping)\nvoluntary_ctxt_switches:\t42\nnonvoluntary_ctxt_switches:\t3\n";
    expect(parseStatus(text)).toEqual({ name: "tokio-rt-worker", voluntary: 42 });
  });

  test("utime and stime are read after the last parenthesis, so a name with spaces and brackets does not shift them", () => {
    const rest = "S 1 1 1 0 -1 4194560 100 0 0 0 7 5 0 0 20 0 1 0 100 1000 100";
    expect(parseStat(`123 (we (ird) name) ${rest}`)).toBe(12);
  });
});

describe("thread deltas", () => {
  test("wakeups add up by thread name, and a thread that began later counts from zero", () => {
    const before = [{ tid: 1, name: "w", voluntary: 10, ticks: 5 }];
    const after = [{ tid: 1, name: "w", voluntary: 16, ticks: 7 }, { tid: 2, name: "w", voluntary: 3, ticks: 1 }, { tid: 3, name: "x", voluntary: 1, ticks: 0 }];
    expect(deltaByName(before, after)).toEqual([{ name: "w", wakeups: 9, ticks: 3 }, { name: "x", wakeups: 1, ticks: 0 }]);
  });
});

describe("busiest threads", () => {
  test("threads are ranked by their own wakeups per second, with their ids", () => {
    const before = [{ tid: 1, name: "w", voluntary: 0, ticks: 0 }, { tid: 2, name: "w", voluntary: 0, ticks: 0 }];
    const after = [{ tid: 1, name: "w", voluntary: 10, ticks: 0 }, { tid: 2, name: "w", voluntary: 40, ticks: 0 }];
    expect(busiestThreads(before, after, 10, 1)).toEqual(["w#2: 4"]);
  });
});

describe("counted requests", () => {
  test("requests group by method and route inside the window only", () => {
    const seen = [
      { at: 1, method: "POST", path: "/daemon/v1/push?x=1" },
      { at: 5, method: "POST", path: "/daemon/v1/push" },
      { at: 6, method: "GET", path: "/daemon/v1/poll" },
      { at: 20, method: "POST", path: "/daemon/v1/push" },
    ];
    expect(countByRoute(seen, 5, 10)).toEqual({ "POST /daemon/v1/push": 1, "GET /daemon/v1/poll": 1 });
    expect(routeOf("/a?b")).toBe("/a");
  });
});
