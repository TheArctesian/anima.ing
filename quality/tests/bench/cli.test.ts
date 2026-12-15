import { describe, expect, test } from "bun:test";
import { animaEnvironment } from "../../src/bench/cli/environment.ts";
import { parseHyperfine } from "../../src/bench/cli/hyperfine.ts";
import { splitLines } from "../../src/bench/cli/mcp-session.ts";
import { requestKeys, startRecording, startReplay } from "../../src/bench/cli/recording.ts";
import { pinned } from "../../src/bench/processes.ts";

describe("anima environment", () => {
  test("a token and a hub are set only when given, so that the bare case keeps the re-exec", () => {
    const bare = animaEnvironment({ home: "/h" });
    expect(Object.keys(bare).sort()).toEqual(["HOME", "PATH", "XDG_CONFIG_HOME"]);
    const full = animaEnvironment({ home: "/h", hub: "http://127.0.0.1:1", token: "t" });
    expect(full["ANIMA_TOKEN"]).toBe("t");
    expect(full["ANIMA_HUB"]).toBe("http://127.0.0.1:1");
  });
});

describe("hyperfine export", () => {
  test("seconds become milliseconds, and the counters come out as medians, in the order of the given names", () => {
    const run = (wall: number, instructions: number): object => ({
      time_wall_clock: { value: wall }, time_user: { value: 0.001 }, time_system: { value: 0.0005 },
      instructions: { value: instructions }, cpu_cycles: { value: 10 }, memory_peak_resident: { value: 2048 },
    });
    const json = JSON.stringify({ results: [{ command: "a b", measurements: [run(0.001, 100), run(0.003, 300), run(0.002, 200)] }] });
    const [only] = parseHyperfine(json, ["named"]);
    expect(only?.name).toBe("named");
    expect(only?.timesMs).toEqual([1, 3, 2]);
    expect(only?.summary.median).toBe(2);
    expect(only?.cpuMs).toBeCloseTo(1.5);
    expect(only?.instructions).toBe(200);
    expect(only?.peakKiB).toBe(2);
  });

  test("a machine with no hardware counters gives NaN, not zero", () => {
    const json = JSON.stringify({ results: [{ command: "x", measurements: [{ time_wall_clock: { value: 0.001 }, time_user: {}, time_system: {} }] }] });
    expect(parseHyperfine(json, ["x"])[0]?.instructions).toBeNaN();
  });
});

describe("mcp lines", () => {
  test("only complete lines are messages, and the rest waits for its newline", () => {
    const { messages, rest } = splitLines('{"id":1,"result":{}}\n\n{"id":2,"res');
    expect(messages).toHaveLength(1);
    expect(messages[0]?.id).toBe(1);
    expect(rest).toBe('{"id":2,"res');
  });
});

describe("request keys", () => {
  test("the loose key ignores variables and spacing of the document", () => {
    const [, loose1] = requestKeys("POST", "/graphql", JSON.stringify({ query: "query  { a }", variables: { x: 1 } }));
    const [, loose2] = requestKeys("POST", "/graphql", JSON.stringify({ query: "query { a }", variables: { x: 2 } }));
    expect(loose1).toBe(loose2);
  });

  test("a body that is not JSON keys on the path", () => {
    expect(requestKeys("GET", "/health", "")[1]).toBe("GET /health");
  });
});

describe("recording and replay", () => {
  test("an answer recorded through the proxy is served again, and a request never recorded is a counted miss", async () => {
    const upstream = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch: () => Response.json({ data: { n: 1 } }) });
    const recording = startRecording(18499, `http://127.0.0.1:${upstream.port}`);
    const body = JSON.stringify({ query: "{ n }", variables: {} });
    await fetch("http://127.0.0.1:18499/graphql", { method: "POST", body });
    recording.stop();
    upstream.stop(true);
    const replay = startReplay(18498, recording.recorded);
    const hit = await fetch("http://127.0.0.1:18498/graphql", { method: "POST", body: JSON.stringify({ query: "{ n }", variables: { other: 1 } }) });
    const miss = await fetch("http://127.0.0.1:18498/graphql", { method: "POST", body: JSON.stringify({ query: "{ m }" }) });
    replay.stop();
    expect(await hit.json()).toEqual({ data: { n: 1 } });
    expect(miss.status).toBe(599);
    expect(replay.served()).toBe(1);
    expect(replay.misses()).toEqual(["POST /graphql"]);
  });
});

describe("pinning", () => {
  test("a command line runs under taskset on the fast cores unless the cores are empty", () => {
    expect(pinned(["x"])).toEqual(["taskset", "-c", "0-3,12-15", "x"]);
    expect(pinned(["x"], "")).toEqual(["x"]);
  });
});
