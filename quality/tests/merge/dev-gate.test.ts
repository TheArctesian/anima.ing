import { describe, expect, test } from "bun:test";
import { mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { devFault } from "../../src/merge/dev-gate.ts";

// A stand-in for `bun run quality:documents`: `bun run` writes the commands that it runs after "$ " to stderr,
// then the gate writes one line for each violation and a count.
function gate(stderr: string, exitCode: number): string[] {
  return ["bun", "-e", `process.stderr.write(${JSON.stringify(stderr)}); process.exit(${exitCode})`];
}

// On macOS the child process reports the physical path behind the /var symlink.
const root = realpathSync(mkdtempSync(join(tmpdir(), "anima-dev-gate-")));
const RED = "$ bun run --cwd quality documents\n$ bun bin/documents.ts\ndocs/plan/priorities.md: link-broken ../plans/gone.md\ndocs/plan/register.md: register-stale run bun run quality:register\ndocuments: 2 violation(s)\n";

describe("PE-T2 the conductor checks dev before it builds a train", () => {
  test("a dev that passes the documents gate gives no fault, so the train is built", () => {
    expect(devFault(root, gate("$ bun bin/documents.ts\n", 0))).toBeUndefined();
  });

  test("a dev that fails gives its first fault, not the commands of bun run or the count", () => {
    expect(devFault(root, gate(RED, 1))).toBe("docs/plan/priorities.md: link-broken ../plans/gone.md");
  });

  test("a long fault is shortened, so one line of the summary holds it", () => {
    const fault = devFault(root, gate(`docs/a.md: broken-link ${"x".repeat(400)}\n`, 1));
    expect(fault?.length).toBe(303);
    expect(fault?.endsWith("...")).toBe(true);
  });

  test("a gate that fails and writes nothing is still a fault, and names the command", () => {
    expect(devFault(root, ["bun", "-e", "process.exit(1)"])).toBe("`bun -e process.exit(1)` failed and wrote nothing");
  });

  test("a gate that cannot start is a fault: a dev that nobody checked gets no train", () => {
    expect(devFault(root, ["anima-no-such-program"])).toBe("`anima-no-such-program` did not start");
  });

  test("the gate runs in the tree that it is given", () => {
    expect(devFault(root, ["bun", "-e", `process.exit(process.cwd() === ${JSON.stringify(root)} ? 0 : 1)`])).toBeUndefined();
  });
});
