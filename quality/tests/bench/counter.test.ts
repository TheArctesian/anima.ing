import { describe, expect, test } from "bun:test";
import { globToRegExp } from "../../src/glob.ts";
import { addFile, emptyCount, isCounted, laneOf, totals, type Lane } from "../../src/bench/count/counter.ts";

describe("counter", () => {
  test.each([
    ["crates/hub/src/main.rs", "hub"],
    ["crates/anima-os-console/src/lib.rs", "machine"],
    ["link/cmd/anima-link/main.go", "machine"],
    ["apps/desktop/src-tauri/src/main.rs", "client"],
    ["crates/anima-cli/src/main.rs", "cli"],
    ["crates/providers/src/lib.rs", "workspace"],
    ["quality/src/bench/count/counter.ts", "harness"],
    ["quality/src/limits.ts", "workspace"],
  ] satisfies [string, Lane][])("puts %s in the lane %s", (path, lane) => {
    expect(laneOf(path)).toBe(lane);
  });

  test("leaves out the documents, the lock files and the generated files", () => {
    const generated = ["crates/hub/migrations/**"].map(globToRegExp);
    expect(isCounted("docs/spec/design-spec.md", generated)).toBe(false);
    expect(isCounted("Cargo.lock", generated)).toBe(false);
    expect(isCounted("link/go.sum", generated)).toBe(false);
    expect(isCounted("crates/hub/migrations/0001_start.sql", generated)).toBe(false);
    expect(isCounted("crates/hub/src/main.rs", generated)).toBe(true);
  });

  test("counts an inline test module of Rust as test code and the rest of the file as product", () => {
    const count = emptyCount();
    const text = [
      "// a comment",
      "fn one() -> &'static str { \"}\" }",
      "",
      "#[cfg(test)]",
      "mod tests {",
      "    #[test]",
      "    fn it() { assert_eq!(super::one(), \"}\"); }",
      "}",
    ].join("\n");
    addFile(count, "crates/hub/src/x.rs", text);
    expect(count.hub).toEqual({ product: 1, test: 5, rest: 0, files: 1 });
  });

  test("counts a test file, a file of an unknown language and a code file apart", () => {
    const count = emptyCount();
    addFile(count, "apps/client/src/lib/x.test.ts", "const a = 1;\n// note\nexpect(a).toBe(1);\n");
    addFile(count, "apps/client/src/lib/x.ts", "export const a = 1;\n");
    addFile(count, "apps/client/package.json", "{\n\n  \"name\": \"x\"\n}\n");
    expect(count.client).toEqual({ product: 1, test: 2, rest: 3, files: 3 });
    expect(totals(count).test).toBe(2);
  });

  test("keeps the harness out of the total", () => {
    const count = emptyCount();
    addFile(count, "quality/src/bench/count/count.ts", "export const a = 1;\n");
    expect(count.harness.product).toBe(1);
    expect(totals(count).product).toBe(0);
  });
});
