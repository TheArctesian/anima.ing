import { join } from "node:path";
import { describe, expect, test } from "bun:test";
import { cloneGrowth } from "../../src/clones/growth.ts";
import { laneOf } from "../../src/clones/lanes.ts";
import { laneOf as countedLaneOf } from "../../src/bench/count/counter.ts";
import { changedPaths, clonePairsOf } from "../../src/clones/scan.ts";

const body = (seed: number): string =>
  Array.from({ length: 40 }, (_, line) => {
    const shapes = [
      `fn f${line}(a: u32) -> u32 { if a > ${seed} { return a - 1; } a + 1 }`,
      `fn g${line}(v: &[u8]) -> usize { let mut t = 0; for b in v { t += *b as usize; } t }`,
      `fn h${line}(s: &str) -> Option<String> { match s.len() { 0 => None, _ => Some(s.to_owned()) } }`,
      `fn k${line}() -> Result<(), Error> { let x = load()?; while x.pending() { x.step()?; } Ok(()) }`,
    ];
    return shapes[(line * seed + (line >> 1)) % shapes.length] ?? "";
  }).join("\n");
const file = (path: string, text: string) => ({ path, text });
const other = (): string => Array.from({ length: 30 }, (_, line) => `export const v${line} = items.filter((x) => x.id === ${line}).map((x) => x.name + "${line}");`).join("\n");

describe("FAS-014 the lane owner", () => {
  test("the harness folder counts as the workspace lane, and every other lane is the lane of the counter", () => {
    expect(laneOf("quality/src/bench/count/counter.ts")).toBe("workspace");
    for (const path of ["crates/hub/src/a.rs", "apps/desktop/a.ts", "design/a.ts", "crates/daemon-core/a.rs", "crates/anima-os-x/a.rs", "crates/guac-protocol/a.rs"]) {
      expect(String(laneOf(path))).toBe(countedLaneOf(path));
    }
  });
});

describe("FAS-014 a list of imports is not behaviour", () => {
  const imports = Array.from({ length: 12 }, (_, line) => `import { item${line}, other${line} } from "../../src/m${line}.ts";`).join("\n");

  test("two files with the same imports and different bodies are no pair", () => {
    const pairs = clonePairsOf([file("a/one.ts", `${imports}\n${other()}`), file("a/two.ts", `${imports}\nexport const z = 1;\n${body(5)}`)]);
    expect(pairs).toEqual([]);
  });

  test("two files with the same body and other imports are still a pair", () => {
    const shared = body(3);
    expect(clonePairsOf([file("a/one.ts", `import { x } from "./x.ts";\n${shared}`), file("a/two.ts", `import { y } from "./y.ts";\n${shared}`)])).toHaveLength(1);
  });
});

describe("the gate on a train and on dev", () => {
  const run = (...args: string[]) =>
    Bun.spawnSync(["bun", "src/clones/main.ts", ...args], { cwd: join(import.meta.dir, "..", ".."), stderr: "pipe", stdout: "pipe" });

  test("a base that does not exist exits 2 and says how to fetch it", () => {
    const result = run("--base", "no-such-ref-for-the-test");
    expect(result.exitCode).toBe(2);
    expect(result.stderr.toString()).toContain("git fetch origin");
  });

  test("dev itself, where the tree equals its base, has no new pair and passes", () => {
    const tree = [file("crates/hub/src/a.rs", body(3)), file("crates/hub/src/b.rs", body(3))];
    const touching = changedPaths(tree, tree);
    expect(touching.size).toBe(0);
    const pairs = clonePairsOf(tree, new Map(), touching);
    expect(pairs).toEqual([]);
    expect(cloneGrowth(pairs, pairs)).toEqual([]);
  });
});

