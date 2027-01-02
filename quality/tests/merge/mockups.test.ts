import { describe, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { FIELDS, mockupTable, recordCells, recordText, withMockupTable, type Cells } from "../../src/documents/mockup-records.ts";
import { checkMockups, MOCKUPS } from "../../src/documents/mockups.ts";
import { layoutChangedSince } from "../../src/documents/screens.ts";
import { settleGenerated } from "../../src/merge/finish.ts";
import { mergedRecord, newerRecord, recordsFromTable, settleMockups } from "../../src/merge/mockups.ts";
import { conflictsForAHand } from "../../src/merge/rules.ts";

const SCREEN = "apps/client/src/lib/projects";
const RECORD = "docs/mockup/records/projects-v2.md";

function git(root: string, ...args: string[]): string {
  const done = Bun.spawnSync(["git", "-c", "user.name=test", "-c", "user.email=test@anima.invalid", ...args], { cwd: root });
  if (done.exitCode !== 0) throw new Error(`git ${args.join(" ")}: ${done.stderr.toString()}`);
  return done.stdout.toString().trim();
}

function write(root: string, path: string, text: string): void {
  mkdirSync(dirname(join(root, path)), { recursive: true });
  writeFileSync(join(root, path), text);
}

function commit(root: string, files: Record<string, string>, message: string): string {
  for (const [path, text] of Object.entries(files)) write(root, path, text);
  git(root, "add", "-A");
  git(root, "commit", "--quiet", "-m", message);
  return git(root, "rev-parse", "--short=8", "HEAD");
}

function cells(compared: string, differences = "None"): Cells {
  return { Mockup: "[projects-v2/index.html](projects-v2/index.html)", Owner: "plan", Screens: `[projects](../../${SCREEN})`, State: "Built", Compared: `\`${compared}\``, Differences: differences };
}

function oldIndex(row: Cells): string {
  return `# Mockups\n\n## Index\n\n| ${FIELDS.join(" | ")} |\n| --- | --- | --- | --- | --- | --- |\n| ${FIELDS.map((field) => row[field]).join(" | ")} |\n`;
}

function newIndex(records: { path: string; text: string }[]): string {
  return `# Mockups\n\n## Index\n\n${mockupTable(records)}\n`;
}

function finish(root: string): string | undefined {
  const record = { path: RECORD, text: readFileSync(join(root, RECORD), "utf8") };
  write(root, MOCKUPS, withMockupTable(readFileSync(join(root, MOCKUPS), "utf8"), mockupTable([record])) ?? "");
  git(root, "add", "-A");
  git(root, "commit", "--quiet", "-m", "merge");
  const index = { path: MOCKUPS, text: readFileSync(join(root, MOCKUPS), "utf8") };
  return checkMockups([index, record], (screen, compared) => layoutChangedSince(root, screen, compared))[0]?.signal;
}

function mergeStopped(root: string, branch: string): void {
  const done = Bun.spawnSync(["git", "merge", "--no-ff", "--no-commit", branch], { cwd: root });
  if (Bun.spawnSync(["git", "rev-parse", "-q", "--verify", "MERGE_HEAD"], { cwd: root }).exitCode !== 0) {
    throw new Error(`git merge ${branch} did not start: ${done.stderr.toString()}`);
  }
}

function conflicted(root: string): string[] {
  return git(root, "diff", "--name-only", "--diff-filter=U").split("\n").filter((path) => path !== "");
}

function repository(): string {
  const root = mkdtempSync(join(tmpdir(), "anima-mockups-"));
  git(root, "init", "--quiet", "--initial-branch=dev");
  // The identity lives in the repository, so a runner with no global git identity can merge too.
  git(root, "config", "user.name", "test");
  git(root, "config", "user.email", "test@anima.invalid");
  return root;
}

describe("PLN-019 the records of the mockups at a merge", () => {
  test("a branch with the old table merges into a dev with records: its comparison becomes the record, with no hand", () => {
    const root = repository();
    const first = commit(root, { [`${SCREEN}/List.svelte`]: "<ul></ul>\n" }, "screen");
    commit(root, { [MOCKUPS]: oldIndex(cells(first)) }, "index");
    git(root, "switch", "--quiet", "-c", "ui/projects");
    const built = commit(root, { [`${SCREEN}/List.svelte`]: "<ul><li></li></ul>\n" }, "screen again");
    commit(root, { [MOCKUPS]: oldIndex(cells(built, "The tiles stay.")) }, "compared");
    git(root, "switch", "--quiet", "dev");
    const record = { path: RECORD, text: recordText(cells(first)) };
    commit(root, { [RECORD]: record.text, [MOCKUPS]: newIndex([record]) }, "records");

    mergeStopped(root, "ui/projects");
    expect(conflicted(root)).toEqual([MOCKUPS]);
    expect(conflictsForAHand(conflicted(root))).toEqual([]);
    expect(settleMockups(root).written.sort()).toEqual([MOCKUPS, RECORD]);
    expect(recordCells(readFileSync(join(root, RECORD), "utf8"))?.Compared).toBe(`\`${built}\``);
    expect(finish(root)).toBeUndefined();
    expect(readFileSync(join(root, MOCKUPS), "utf8")).toContain("The tiles stay.");
  }, 60_000);

  test("a record that both sides changed: the comparison at the later commit is kept, with no hand", () => {
    const root = repository();
    const first = commit(root, { [`${SCREEN}/List.svelte`]: "<ul></ul>\n" }, "screen");
    const start = recordText(cells(first));
    commit(root, { [RECORD]: start, [MOCKUPS]: newIndex([{ path: RECORD, text: start }]) }, "record");
    git(root, "switch", "--quiet", "-c", "ui/words");
    commit(root, { [RECORD]: recordText(cells(first, "Branch.")) }, "a difference");
    git(root, "switch", "--quiet", "dev");
    const later = commit(root, { [`${SCREEN}/Head.svelte`]: "<h2></h2>\n" }, "head");
    commit(root, { [RECORD]: recordText(cells(later, "Dev.")) }, "compared again");

    mergeStopped(root, "ui/words");
    expect(conflicted(root)).toEqual([RECORD]);
    expect(conflictsForAHand(conflicted(root))).toEqual([]);
    settleMockups(root);
    expect(recordCells(readFileSync(join(root, RECORD), "utf8"))?.Differences).toBe("Dev.");
    expect(finish(root)).toBeUndefined();
  }, 60_000);

  test("the record with the comparison at the later commit wins; with no order the incoming one wins", () => {
    const at = (commit: string) => recordText(cells(commit));
    const chain = (a: string, b: string) => a === "aaaaaaa" && b === "bbbbbbb";
    expect(newerRecord(at("bbbbbbb"), at("aaaaaaa"), chain)).toBe(at("bbbbbbb"));
    expect(newerRecord(at("aaaaaaa"), at("bbbbbbb"), chain)).toBe(at("bbbbbbb"));
    expect(newerRecord(at("ccccccc"), at("ddddddd"), () => false)).toBe(at("ddddddd"));
    expect(newerRecord(at("ccccccc"), recordText({ ...cells("x"), Compared: "Not compared" }), () => false)).toBe(at("ccccccc"));
  });

  test("only the rows that a branch changed or added after the base become records", () => {
    const base = oldIndex(cells("aaaaaaa"));
    expect([...recordsFromTable(base, base).keys()]).toEqual([]);
    expect([...recordsFromTable(oldIndex(cells("bbbbbbb")), base).keys()]).toEqual([RECORD]);
  });
});

/** `dev` and a branch each change a layout file of one screen and write their own comparison. */
function bothCompared(devFile: string, branchFile: string, devCompares = true): string {
  const root = repository();
  const list = Array.from({ length: 30 }, (_, at) => `<p>${at}</p>\n`);
  const first = commit(root, { [`${SCREEN}/List.svelte`]: list.join(""), [`${SCREEN}/Head.svelte`]: "<h2></h2>\n" }, "screen");
  const start = recordText(cells(first));
  commit(root, { [RECORD]: start, [MOCKUPS]: newIndex([{ path: RECORD, text: start }]) }, "record");
  const change = (path: string, at: number, day: string, compares: boolean): void => {
    const lines = readFileSync(join(root, SCREEN, path), "utf8").split("\n");
    lines[at] = `<b>${day}</b>`;
    const built = commit(root, { [`${SCREEN}/${path}`]: lines.join("\n") }, day);
    if (compares) commit(root, { [RECORD]: `${start}\n- Compared: \`${built}\` (${day})\n` }, `compared ${day}`);
  };
  git(root, "switch", "--quiet", "-c", "ui/branch");
  change(branchFile, 0, "branch", true);
  git(root, "switch", "--quiet", "dev");
  change(devFile, devFile === "List.svelte" ? 29 : 0, "dev", devCompares);
  mergeStopped(root, "ui/branch");
  settleMockups(root);
  return root;
}

describe("PLN-019 a mockup that both sides of a merge compared", () => {
  test("two branches that compared their own files of one screen merge, and both comparisons stay", () => {
    const root = bothCompared("Head.svelte", "List.svelte");
    const text = readFileSync(join(root, RECORD), "utf8");
    expect(text).not.toContain("<<<<<<<");
    expect(text).toContain("(dev)");
    expect(recordCells(text)?.Compared).toContain("(branch)");
    expect(finish(root)).toBeUndefined();
  }, 60_000);

  test("a file that both sides changed was compared by neither, so the merge asks for a comparison", () => {
    expect(finish(bothCompared("List.svelte", "List.svelte"))).toBe("screen-changed-after-mockup");
  }, 60_000);

  test("a change of dev that nobody compared still asks for a comparison", () => {
    expect(finish(bothCompared("Head.svelte", "List.svelte", false))).toBe("screen-changed-after-mockup");
  }, 60_000);

  test("on one branch an older comparison does not excuse a change after the last one", () => {
    const root = repository();
    const first = commit(root, { [`${SCREEN}/List.svelte`]: "<ul></ul>\n" }, "screen");
    const second = commit(root, { [`${SCREEN}/List.svelte`]: "<ol></ol>\n" }, "screen again");
    commit(root, { [`${SCREEN}/List.svelte`]: "<ul></ul>\n" }, "back");
    expect(layoutChangedSince(root, SCREEN, [first, second])).toBe(1);
    expect(layoutChangedSince(root, SCREEN, ["0123456789", second])).toBe(1);
    expect(layoutChangedSince(root, SCREEN, [second, "0123456789"])).toBeUndefined();
  }, 60_000);

  test("sides that also differ in another field are not mixed: the newer record wins whole", () => {
    const base = recordText(cells("aaaaaaa"));
    const ours = recordText(cells("bbbbbbb", "Ours."));
    const theirs = recordText(cells("ccccccc", "Theirs."));
    expect(mergedRecord(base, ours, theirs, () => false)).toBe(theirs);
    expect(mergedRecord(base, ours, theirs, () => true)).toBe(ours);
  });

  test("the indented notes below a comparison stay with it", () => {
    const base = recordText(cells("aaaaaaa"));
    const noted = "- Compared: `bbbbbbb` (dev)\n  - Frame 1 fits.\n";
    const merged = mergedRecord(base, `${base}\n${noted}`, `${base}\n- Compared: \`ccccccc\` (branch)\n`, () => false);
    expect(merged).toBe(`${base}\n${noted}\n- Compared: \`ccccccc\` (branch)\n`);
  });
});

const DEVICES = "docs/mockup/records/devices.md";

function devicesRecord(compared: string): { path: string; text: string } {
  return { path: DEVICES, text: recordText({ ...cells(compared), Mockup: "[devices/index.html](devices/index.html)" }) };
}

function indexWith(intro: string, records: { path: string; text: string }[]): string {
  return `# Mockups\n\n${intro}\n\n## Index\n\n${mockupTable(records)}\n`;
}

describe("PLN-019 the index of the mockups at a merge: the table is generated, the rest merges", () => {
  test("two branches that each add a record merge with no hand, and a line that the branch wrote is kept", () => {
    const root = repository();
    const first = commit(root, { [`${SCREEN}/List.svelte`]: "<ul></ul>\n", [MOCKUPS]: indexWith("Intro.", []) }, "start");
    git(root, "switch", "--quiet", "-c", "ui/devices");
    const devices = devicesRecord(first);
    commit(root, { [DEVICES]: devices.text, [MOCKUPS]: indexWith("Intro, written again.", [devices]) }, "devices");
    git(root, "switch", "--quiet", "dev");
    const projects = { path: RECORD, text: recordText(cells(first)) };
    commit(root, { [RECORD]: projects.text, [MOCKUPS]: indexWith("Intro.", [projects]) }, "projects");

    mergeStopped(root, "ui/devices");
    expect(conflicted(root)).toEqual([MOCKUPS]);
    expect(settleGenerated(root)).toBeUndefined();
    const index = readFileSync(join(root, MOCKUPS), "utf8");
    expect(index).toContain("Intro, written again.");
    expect(withMockupTable(index, mockupTable([devices, projects]))).toContain("devices/index.html");
  }, 60_000);

  test("a line that both sides wrote differently stops the merge: a person solves it", () => {
    const root = repository();
    commit(root, { [MOCKUPS]: indexWith("Intro.", []) }, "start");
    git(root, "switch", "--quiet", "-c", "docs/intro");
    commit(root, { [MOCKUPS]: indexWith("Intro of the branch.", []) }, "branch");
    git(root, "switch", "--quiet", "dev");
    commit(root, { [MOCKUPS]: indexWith("Intro of dev.", []) }, "dev");

    mergeStopped(root, "docs/intro");
    expect(settleMockups(root).conflict).toBe(`a conflict in the part of ${MOCKUPS} that a person writes`);
    expect(settleGenerated(root)).toBe(`a conflict in the part of ${MOCKUPS} that a person writes`);
  }, 60_000);

  test("a conflict in any other file is not settled", () => {
    const root = repository();
    commit(root, { "crates/hub/src/lib.rs": "a\n", [MOCKUPS]: indexWith("Intro.", []) }, "start");
    git(root, "switch", "--quiet", "-c", "hub/x");
    commit(root, { "crates/hub/src/lib.rs": "b\n" }, "branch");
    git(root, "switch", "--quiet", "dev");
    commit(root, { "crates/hub/src/lib.rs": "c\n" }, "dev");

    mergeStopped(root, "hub/x");
    expect(settleGenerated(root)).toBe("a conflict in crates/hub/src/lib.rs");
  }, 60_000);
});
