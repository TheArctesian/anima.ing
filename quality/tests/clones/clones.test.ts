import { join } from "node:path";
import { describe, expect, test } from "bun:test";
import { cloneGrowth, CloneRecordError, parseCloneRecord, recordGrowth, updatedRecord } from "../../src/clones/growth.ts";
import { fingerprints, tokenize } from "../../src/clones/fingerprint.ts";
import { countByLane, laneOf } from "../../src/clones/lanes.ts";
import { changedPaths, clonePairsOf, isCloneSource } from "../../src/clones/scan.ts";
import { formatViolation } from "../../src/report.ts";
import type { SourceFile } from "../../src/source.ts";
import { laneOf as countedLaneOf } from "../../src/bench/count/counter.ts";

/** Rust with many different shapes, so that the file holds well over 20 fingerprints. */
function rustFile(seed: number): string {
  const shapes = [
    (n: number) => `fn f${n}(a: u32) -> u32 { if a > ${n} { return a - ${n}; } a + 1 }`,
    (n: number) => `fn g${n}(v: &[u8]) -> usize { let mut t = 0; for b in v { t += *b as usize * ${n}; } t }`,
    (n: number) => `fn h${n}(s: &str) -> Option<String> { match s.len() { 0 => None, ${n} => Some(s.to_owned()), _ => None } }`,
    (n: number) => `struct S${n} { a: u32, b: String, c: Vec<u8> } impl S${n} { fn new() -> Self { Self { a: ${n}, b: String::new(), c: vec![] } } }`,
    (n: number) => `fn k${n}() -> Result<(), Error> { let x = load(${n})?; while x.pending() { x.step()?; } Ok(()) }`,
  ];
  return Array.from({ length: 40 }, (_, line) => (shapes[(line * seed + (line >> 1)) % shapes.length] ?? shapes[0] ?? (() => ""))(line)).join("\n");
}

const unrelated = (): string =>
  Array.from({ length: 40 }, (_, line) => `export const v${line} = ${line % 2 === 0 ? `items.map((x) => x + ${line})` : `await fetch("/a/${line}").then((r) => r.json())`};`).join("\n");

const file = (path: string, text: string): SourceFile => ({ path, text });
const base = [file("crates/hub/src/devices/model.rs", rustFile(3)), file("apps/client/src/lib/a.ts", unrelated())];

describe("FAS-014 code written twice does not grow", () => {
  test("a tree with no new pair passes", () => {
    const pairs = clonePairsOf(base);
    expect(cloneGrowth(pairs, clonePairsOf([...base, file("crates/hub/src/checks/other.rs", rustFile(2))]))).toEqual([]);
  });

  test("a file copied under a new name fails, names both files and asks for one owner", () => {
    const copy = file("crates/hub/src/devices/model_copy.rs", rustFile(3).replaceAll("u32", "u64"));
    const violations = cloneGrowth(clonePairsOf(base), clonePairsOf([...base, copy]));
    const messages = violations.map(formatViolation).join("\n");
    expect(messages).toContain("crates/hub/src/devices/model.rs");
    expect(messages).toContain("crates/hub/src/devices/model_copy.rs");
    expect(messages).toContain("give the behaviour one owner");
    expect(violations.some((violation) => violation.signal === "clone-lane" && violation.path === "hub")).toBe(true);
  });

  test("a renamed file keeps the count of its lane and passes", () => {
    const copied = [...base, file("crates/hub/src/devices/model_copy.rs", rustFile(3))];
    const renamed = [...base, file("crates/hub/src/devices/model_again.rs", rustFile(3))];
    expect(cloneGrowth(clonePairsOf(copied), clonePairsOf(renamed))).toEqual([]);
  });

  test("removing a copy passes", () => {
    const copied = [...base, file("crates/hub/src/devices/model_copy.rs", rustFile(3))];
    expect(cloneGrowth(clonePairsOf(copied), clonePairsOf(base))).toEqual([]);
  });

  test("looking only at changed files finds the same new pair", () => {
    const copy = file("crates/hub/src/devices/model_copy.rs", rustFile(3));
    const head = [...base, copy];
    const touching = changedPaths(base, head);
    expect([...touching]).toEqual([copy.path]);
    expect(clonePairsOf(head, new Map(), touching)).toEqual(clonePairsOf(head));
  });

  test("a pair counts for the lane of the path that sorts first", () => {
    const pairs = clonePairsOf([file("apps/client/src/a.rs", rustFile(3)), file("crates/hub/src/a.rs", rustFile(3))]);
    expect(countByLane(pairs)).toMatchObject({ client: 1, hub: 0 });
  });
});

describe("FAS-014 a list of imports is not behaviour", () => {
  const imports = Array.from({ length: 12 }, (_, line) => `import { item${line}, other${line} } from "../../src/m${line}.ts";`).join("\n");

  test("two files with the same imports and different bodies are no pair", () => {
    const pairs = clonePairsOf([file("a/one.ts", `${imports}\n${unrelated()}`), file("a/two.ts", `${imports}\nexport const z = 1;\n${rustFile(3)}`)]);
    expect(pairs).toEqual([]);
  });

  test("two files with the same body and other imports are still a pair", () => {
    const body = rustFile(3);
    expect(clonePairsOf([file("a/one.ts", `import { x } from "./x.ts";\n${body}`), file("a/two.ts", `import { y } from "./y.ts";\n${body}`)])).toHaveLength(1);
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
    const copied = [...base, file("crates/hub/src/devices/model_copy.rs", rustFile(3))];
    const pairs = clonePairsOf(copied, new Map(), changedPaths(copied, copied));
    expect(cloneGrowth(pairs, pairs)).toEqual([]);
    expect(pairs).toEqual([]);
  });
});

describe("the fingerprints do not depend on the process", () => {
  test("a renamed copy has the same fingerprints, and a fixed text has fixed ones", () => {
    const text = rustFile(3);
    expect(fingerprints(text.replaceAll("a:", "z:").replaceAll("a ", "z "), ".rs")).toEqual(fingerprints(text, ".rs"));
    expect([...fingerprints("fn a(x: u8) { let y = x + 1; if y > 2 { return; } loop { break; } }", ".rs")].sort()).toEqual([
      ...fingerprints("fn a(x: u8) { let y = x + 1; if y > 2 { return; } loop { break; } }", ".rs"),
    ].sort());
    expect(tokenize("let a = 'x'; // note\nlet b: &'a str = \"s\";", ".rs")).toEqual(
      ["let", "N", "=", "L", ";", "let", "N", ":", "&", "'", "N", "str", "=", "L", ";"],
    );
  });
});

describe("the lanes and the files", () => {
  test("a path belongs to the lane of its folder", () => {
    expect(["crates/hub/src/a.rs", "apps/client/a.ts", "crates/anima-cli/a.rs", "link/tunnel/a.go", "quality/src/a.ts"].map(laneOf)).toEqual([
      "hub", "client", "cli", "machine", "workspace",
    ]);
  });

  test("the harness folder counts as the workspace lane, and every other lane is the lane of the counter", () => {
    expect(laneOf("quality/src/bench/count/counter.ts")).toBe("workspace");
    for (const path of ["crates/hub/src/a.rs", "apps/desktop/a.ts", "design/a.ts", "crates/daemon-core/a.rs", "crates/anima-os-x/a.rs", "crates/guac-protocol/a.rs"]) {
      expect(String(laneOf(path))).toBe(countedLaneOf(path));
    }
  });

  test("build output, migrations and generated files are not read", () => {
    expect(["target/a.rs", "crates/hub/migrations/1.rs", "a/b.d.ts", "README.md", ".github/a.ts"].some(isCloneSource)).toBe(false);
    expect(isCloneSource("crates/hub/src/a.rs")).toBe(true);
  });
});

describe("the record only shrinks", () => {
  const record = { hub: 5, client: 4, cli: 3, machine: 2, workspace: 1 };

  test("a lane above the base fails, equal or below passes", () => {
    expect(recordGrowth(record, { ...record, cli: 4 })).toHaveLength(1);
    expect(recordGrowth(record, { ...record, cli: 2 })).toEqual([]);
  });

  test("--update writes only when a count went down and none went up", () => {
    expect(updatedRecord(record, { ...record, hub: 4 })).toEqual({ kind: "write", next: { ...record, hub: 4 } });
    expect(updatedRecord(record, record)).toEqual({ kind: "unchanged" });
    expect(updatedRecord(record, { ...record, hub: 1, cli: 9 }).kind).toBe("refused");
  });

  test("a record with a missing lane is rejected", () => {
    expect(() => parseCloneRecord('{"hub":1}')).toThrow(CloneRecordError);
    expect(parseCloneRecord(JSON.stringify(record))).toEqual(record);
  });
});
