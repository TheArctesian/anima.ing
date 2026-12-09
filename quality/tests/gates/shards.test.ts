import { describe, expect, test } from "bun:test";
import { archiveGate, gateList, keptGoing, parseShard, shardGate } from "../../src/gates/gates.ts";
import { crateGates } from "../../src/gates/test-only.ts";

const rustTest = gateList("x").find((gate) => gate.name === "rust-test");
if (rustTest === undefined) throw new Error("no rust-test gate");
const narrowed = crateGates([rustTest], ["anima-hub", "anima-cli"])[0];
if (narrowed === undefined) throw new Error("no narrowed rust-test gate");

describe("the gate rust-test in parts (B8x)", () => {
  test("a part is K/N with 1 <= K <= N", () => {
    expect(parseShard("2/4")).toEqual({ index: 2, count: 4 });
    expect(parseShard("1/1")).toEqual({ index: 1, count: 1 });
    for (const text of ["0/4", "5/4", "4", "a/b", "1/4/2", "-1/4", ""]) expect(parseShard(text), text).toBeUndefined();
  });

  test("the archive holds the tests that the gate selects and starts no database", () => {
    expect(archiveGate(rustTest, "/t/a.tar.zst").argv.join(" ")).toBe("cargo nextest archive --workspace --archive-file /t/a.tar.zst");
    expect(archiveGate(narrowed, "a.tar.zst").argv.join(" ")).toBe("cargo nextest archive -p anima-hub -p anima-cli --archive-file a.tar.zst");
  });

  test("a part runs its share of the archive in the checkout, against the throwaway PostgreSQL", () => {
    expect(shardGate(rustTest, "/t/a.tar.zst", { index: 3, count: 4 }).argv.join(" ")).toBe(
      "bun quality/bin/with-postgres.ts cargo-nextest nextest run --archive-file /t/a.tar.zst --workspace-remap . --extract-to . --extract-overwrite --partition hash:3/4",
    );
  });

  test("a part keeps the choices of the gate that do not select tests", () => {
    expect(shardGate(narrowed, "a", { index: 1, count: 1 }).argv.slice(-2)).toEqual(["hash:1/1", "--no-tests=pass"]);
    const kept = keptGoing([rustTest])[0];
    if (kept === undefined) throw new Error("no kept gate");
    expect(shardGate(kept, "a", { index: 1, count: 2 }).argv.at(-1)).toBe("--no-fail-fast");
    expect(archiveGate(kept, "a").argv).not.toContain("--no-fail-fast");
  });
});
