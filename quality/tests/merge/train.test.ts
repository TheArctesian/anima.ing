import { describe, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { commitThenCheck } from "../../src/merge/commit.ts";
import { members, stack } from "../../src/merge/stack.ts";
import { firstFault } from "../../src/merge/finish.ts";
import { batch, firstHalf, firstReadyBatch, MOST, queue, standing, trainName, verdict, type GatesRun, type Tip, type TrainNotes } from "../../src/merge/train.ts";

function gatesRun(headBranch: string, headSha: string, conclusion: string | null, updatedAt = "2026-11-20T04:00:00Z"): GatesRun {
  const event = headBranch.startsWith("train/") ? "workflow_dispatch" : "push";
  return { databaseId: 1, attempt: 1, headBranch, headSha, event, status: conclusion === null ? "in_progress" : "completed", conclusion, updatedAt };
}

const notInDev = (): boolean => false;
const noNotes: TrainNotes = { refused: new Map(), leftOut: new Map() };
const refusedAt = (sha: string, at: string): TrainNotes => ({ ...noNotes, refused: new Map([[sha, at]]) });
const leftOutAt = (sha: string, note: string): TrainNotes => ({ ...noNotes, leftOut: new Map([[sha, note]]) });

describe("R-252 which branches the next train holds", () => {
  const tips: Tip[] = [
    { branch: "ui/b", sha: "b1" },
    { branch: "hub/a", sha: "a1" },
    { branch: "docs/c", sha: "c2" },
    { branch: "dev", sha: "d0" },
    { branch: "main", sha: "m0" },
    { branch: "train/d0-x", sha: "t0" },
    { branch: "platform/windows-desktop", sha: "w0" },
    { branch: "staging", sha: "s0" },
  ];

  test("each branch whose tip passed its own gates, the oldest pass first; excluding dev, main, train refs and the Windows platform branch", () => {
    const runs = [
      gatesRun("ui/b", "b1", "success", "2026-11-20T04:10:00Z"),
      gatesRun("hub/a", "a1", "success", "2026-11-20T04:30:00Z"),
      gatesRun("dev", "d0", "success"),
      gatesRun("train/d0-x", "t0", "success"),
      gatesRun("platform/windows-desktop", "w0", "success"),
      gatesRun("staging", "s0", "success"),
    ];
    expect(queue(tips, runs, noNotes, notInDev).map((tip) => tip.branch)).toEqual(["ui/b", "hub/a"]);
  });

  test("a pass of an older commit of the branch does not count, and no run that failed or still runs", () => {
    const runs = [gatesRun("docs/c", "c1", "success"), gatesRun("ui/b", "b1", "failure"), gatesRun("hub/a", "a1", null)];
    expect(queue(tips, runs, noNotes, notInDev)).toEqual([]);
  });

  test("a branch that dev already holds is not taken again", () => {
    const runs = [gatesRun("ui/b", "b1", "success"), gatesRun("hub/a", "a1", "success")];
    expect(queue(tips, runs, noNotes, (sha) => sha === "b1").map((tip) => tip.branch)).toEqual(["hub/a"]);
  });

  test("a tip that failed alone stays out until its own gates pass again after that failure", () => {
    const runs = [gatesRun("ui/b", "b1", "success", "2026-11-20T04:10:00Z")];
    expect(queue(tips, runs, refusedAt("b1", "2026-11-20T05:00:00.000Z"), notInDev)).toEqual([]);
    const again = [...runs, gatesRun("ui/b", "b1", "success", "2026-11-20T05:40:00Z")];
    expect(queue(tips, again, refusedAt("b1", "2026-11-20T05:00:00.000Z"), notInDev)).toHaveLength(1);
  });

  test("each branch that is not taken has a reason, and a branch in dev is not named", () => {
    const runs = [
      gatesRun("ui/b", "b1", "failure"),
      gatesRun("hub/a", "a1", null),
      gatesRun("docs/c", "c1", "success"),
      gatesRun("hosted/d", "d1", "success", "2026-11-20T04:10:00Z"),
    ];
    const all = [...tips, { branch: "hosted/d", sha: "d1" }, { branch: "new/e", sha: "e1" }, { branch: "old/f", sha: "f1" }];
    const reasons = new Map(standing(all, runs, refusedAt("d1", "2026-11-20T05:00:00.000Z"), (sha) => sha === "f1").map((each) => [each.tip.branch, each.reason]));
    expect(reasons.get("ui/b")).toContain('ended with "failure"');
    expect(reasons.get("hub/a")).toBe("its gates still run");
    expect(reasons.get("docs/c")).toBe("its gates passed for an older commit (c1), not for its tip");
    expect(reasons.get("hosted/d")).toContain("failed alone in a train");
    expect(reasons.get("new/e")).toBe("its gates did not run for its tip");
    expect([...reasons.keys()].sort()).toEqual(["docs/c", "hosted/d", "hub/a", "new/e", "ui/b"]);
  });

});

describe("R-252 how many branches the next train holds", () => {
  const many = Array.from({ length: MOST + 5 }, (_, at) => ({ branch: `work/${String(at).padStart(2, "0")}`, sha: `s${at}` }));
  const waiting = queue(many, many.map((tip) => gatesRun(tip.branch, tip.sha, "success")), noNotes, notInDev);

  test("one train holds a limited number of branches", () => {
    expect(batch(waiting, () => []).taken).toHaveLength(MOST);
  });

  test("preflight advances past an empty group and stops at the first group that can publish", () => {
    const candidates = [...waiting, ...many.map((tip) => ({ branch: `later/${tip.branch}`, sha: `later-${tip.sha}` }))];
    const rejected = candidates[0];
    const admitted = candidates[MOST + 1];
    const attempted: Tip[][] = [];

    expect(firstReadyBatch(candidates, (tip) => tip === rejected ? ["shared.txt"] : [], (chosen) => {
      attempted.push(chosen.taken);
      return chosen.taken.some((tip) => tip === admitted);
    })).toBe(true);
    expect(attempted).toEqual([candidates.slice(1, MOST + 1), candidates.slice(MOST + 1, 2 * MOST + 1)]);
  });

  test("a branch that conflicts with dev takes no place: the train is filled with the next branches that merge", () => {
    const conflicting = new Set(["work/00", "work/03"]);
    const chosen = batch(waiting, (tip) => (conflicting.has(tip.branch) ? ["docs/plan/priorities.md"] : []));
    expect(chosen.taken).toEqual(many.filter((tip) => !conflicting.has(tip.branch)).slice(0, MOST));
    expect(chosen.conflicts.map((each) => [each.tip.branch, each.paths])).toEqual([
      ["work/00", ["docs/plan/priorities.md"]],
      ["work/03", ["docs/plan/priorities.md"]],
    ]);
  });
});

describe("R-252 what happens to a train", () => {
  test("it lands only when the gates passed for its own commit", () => {
    expect(verdict("t1", [])).toBe("start-gates");
    expect(verdict("t1", [gatesRun("train/x", "t0", "success")])).toBe("start-gates");
    expect(verdict("t1", [gatesRun("train/x", "t1", null)])).toBe("wait");
    expect(verdict("t1", [gatesRun("train/x", "t1", "success")])).toBe("land");
    expect(verdict("t1", [gatesRun("ui/b", "t1", "success")])).toBe("start-gates");
  });

  test("a failure splits it, and a cancelled run is no verdict", () => {
    expect(verdict("t1", [gatesRun("train/x", "t1", "failure")])).toBe("split");
    for (const conclusion of ["cancelled", "timed_out"]) {
      expect(verdict("t1", [gatesRun("train/x", "t1", conclusion)])).toBe("build-again");
    }
    expect(firstHalf(["a", "b", "c", "d", "e"])).toEqual(["a", "b", "c"]);
    expect(firstHalf(["a", "b"])).toEqual(["a"]);
  });

  test("a required job failure splits a running train unless another attempt can still pass", () => {
    const running = gatesRun("train/x", "t1", null);
    const failed = { ...running, failedJob: "rust-lint" };
    expect(verdict("t1", [failed])).toBe("split");
    expect(verdict("t1", [failed, running])).toBe("wait");
    expect(verdict("t1", [failed, gatesRun("train/x", "t1", "success")])).toBe("wait");
  });

  test("a disconnected runner keeps the train until one targeted retry can run", () => {
    const interrupted = { ...gatesRun("train/x", "t1", null), failedJob: "rust-lint", retryJob: 42 };
    const ended = { ...interrupted, status: "completed", conclusion: "failure" };
    expect(verdict("t1", [interrupted])).toBe("wait");
    expect(verdict("t1", [ended])).toBe("retry");
    expect(verdict("t1", [{ ...ended, attempt: 2, status: "queued", conclusion: null }])).toBe("wait");
    expect(verdict("t1", [{ ...ended, attempt: 2 }])).toBe("split");
    expect(verdict("t1", [{ ...ended, attempt: 2, conclusion: "success" }])).toBe("land");
    expect(verdict("t1", [{ ...ended, conclusion: "cancelled" }])).toBe("build-again");
    expect(verdict("t1", [ended, { ...ended, databaseId: 2 }])).toBe("split");
  });

  test("two trains on one commit of dev have different names", () => {
    const sha = "0123456789abcdef";
    expect(trainName(sha, new Date("2026-11-20T04:30:58Z"))).toBe("train/01234567-20261120t043058");
    expect(trainName(sha, new Date("2026-11-20T04:30:59Z"))).not.toBe(trainName(sha, new Date("2026-11-20T04:30:58Z")));
  });
});

function git(root: string, ...args: string[]): string {
  const done = Bun.spawnSync(["git", ...args], { cwd: root });
  if (done.exitCode !== 0) throw new Error(`git ${args.join(" ")}: ${done.stderr.toString()}`);
  return done.stdout.toString().trim();
}

function commit(root: string, path: string, text: string): string {
  mkdirSync(dirname(join(root, path)), { recursive: true });
  writeFileSync(join(root, path), text);
  git(root, "add", "-A");
  git(root, "commit", "--quiet", "-m", path);
  return git(root, "rev-parse", "HEAD");
}

function repository(): { root: string; tips: Tip[] } {
  const root = mkdtempSync(join(tmpdir(), "anima-train-"));
  git(root, "init", "--quiet", "--initial-branch=dev");
  git(root, "config", "user.name", "test");
  git(root, "config", "user.email", "test@anima.invalid");
  commit(root, "shared.txt", "one\n");
  const tips = [["hub/a", "shared.txt", "a\n"], ["ui/clash", "shared.txt", "clash\n"], ["docs/c", "c.txt", "c\n"]].map(([branch = "", path = "", text = ""]) => {
    git(root, "switch", "--quiet", "-c", branch, "dev");
    return { branch, sha: commit(root, path, text) };
  });
  git(root, "switch", "--quiet", "dev");
  return { root, tips };
}

describe("R-252 the commit of a train", () => {
  const finish = (root: string) => (tip: Tip) => commitThenCheck(root, `Merge origin/${tip.branch} into dev\n`, () => undefined);

  test("the branches are merged one on the other in their order, and a branch with a conflict is left out", () => {
    const { root, tips } = repository();
    const base = git(root, "rev-parse", "HEAD");
    const made = stack(root, tips, finish(root));
    expect(made.merged.map((tip) => tip.branch)).toEqual(["hub/a", "docs/c"]);
    expect(made.leftOut).toEqual([{ branch: "ui/clash", reason: "a conflict in shared.txt" }]);
    expect(git(root, "status", "--porcelain")).toBe("");
    expect(members(root, base, "HEAD")).toEqual([tips[0], tips[2]] as Tip[]);
    expect(git(root, "merge-base", "--is-ancestor", base, "HEAD")).toBe("");
  }, 60_000);

  test("a branch whose document gates fail on its merge commit is left out, and the next branch still joins", () => {
    const { root, tips } = repository();
    const failing = (tip: Tip): string | undefined =>
      commitThenCheck(root, `Merge origin/${tip.branch} into dev\n`, () => (tip.branch === "hub/a" ? "documents" : undefined));
    const made = stack(root, [tips[0], tips[2]] as Tip[], failing);
    expect(made.merged.map((tip) => tip.branch)).toEqual(["docs/c"]);
    expect(made.leftOut).toEqual([{ branch: "hub/a", reason: "documents" }]);
  }, 60_000);
});

describe("R-252 a branch that a train left out waits for a new commit, and says why in one line", () => {
  const tips: Tip[] = [
    { branch: "ui/b", sha: "b1" },
    { branch: "hub/a", sha: "a1" },
  ];

  test("a tip that a train left out is not queued again, and says why until the branch moves", () => {
    const note = "2026-11-20T05:00:00.000Z\n`bun run quality:documents` failed on the merge commit: a\nb";
    const runs = [gatesRun("ui/b", "b1", "success", "2026-11-20T04:10:00Z"), gatesRun("hub/a", "a1", "success", "2026-11-20T04:30:00Z")];
    expect(queue(tips, runs, leftOutAt("b1", note), notInDev).map((tip) => tip.branch)).toEqual(["hub/a"]);
    const reasons = new Map(standing(tips, runs, leftOutAt("b1", note), notInDev).map((each) => [each.tip.branch, each.reason]));
    expect(reasons.get("ui/b")).toBe("left out at 2026-11-20T05:00:00.000Z: `bun run quality:documents` failed on the merge commit: a b; push a new commit");
  });

  test("the same branch with a new tip is queued again, in the order of its new pass", () => {
    const moved = tips.map((tip) => (tip.branch === "ui/b" ? { ...tip, sha: "b2" } : tip));
    const runs = [gatesRun("hub/a", "a1", "success", "2026-11-20T04:30:00Z"), gatesRun("ui/b", "b2", "success", "2026-11-20T05:30:00Z")];
    expect(queue(moved, runs, leftOutAt("b1", "2026-11-20T05:00:00.000Z\na conflict in shared.txt"), notInDev).map((tip) => tip.branch)).toEqual(["hub/a", "ui/b"]);
  });

  test("the reason of a failed check names its first fault, not the command that bun runs", () => {
    const said = "$ bun quality/bin/documents.ts\ndocs/mockup/README.md: screen-changed-after-mockup apps/client/src/routes/devices has 1 layout file(s)\ndocuments: 1 violation(s)\n";
    expect(firstFault(said)).toBe(": docs/mockup/README.md: screen-changed-after-mockup apps/client/src/routes/devices has 1 layout file(s)");
    expect(firstFault("")).toBe("");
  });
});
