// The merge train (R-252). One call does one step: it settles the train that exists, or builds the next one.
// It moves `dev` only forward, to a commit whose gates passed, and never touches `main`.
import { appendFileSync } from "node:fs";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { carry, changed } from "../src/merge/carry.ts";
import { devFault } from "../src/merge/dev-gate.ts";
import { finishMerge } from "../src/merge/finish.ts";
import { isDocument } from "../src/gates/tier.ts";
import { readNotes, saveNote } from "../src/merge/notes.ts";
import { conflictsForAHand, parseMergeRule } from "../src/merge/rules.ts";
import { members, stack, type LeftOut } from "../src/merge/stack.ts";
import { batch, firstHalf, oneLine, queue, standing, TRAIN, trainName, verdict, type Batch, type GatesRun, type Tip, type TrainNotes } from "../src/merge/train.ts";
import { failedGate, runnerDisconnected, type GateJob, type JobAnnotation } from "../src/merge/train-gates.ts";
import { REPO_ROOT } from "../src/repository.ts";

const INTO = "dev";
const NOTES = "refs/notes/train";
/** The notes of the tips that a train left out: the time, then the reason in one line. */
const LEFT_OUT = "refs/notes/train-left-out";
/** A run that was just started is not in the list of GitHub at once: a train this young waits. */
const YOUNG_SECONDS = 180;

function run(argv: string[]): { ok: boolean; out: string } {
  const done = Bun.spawnSync(argv, { cwd: REPO_ROOT, stdout: "pipe", stderr: "pipe" });
  return { ok: done.exitCode === 0, out: done.stdout.toString().trim() };
}

function say(text: string): void {
  console.log(`train: ${text}`);
  const summary = process.env["GITHUB_STEP_SUMMARY"];
  if (summary !== undefined) appendFileSync(summary, `${text}\n\n`);
}

function must(argv: string[]): string {
  const done = run(argv);
  if (!done.ok) {
    console.error(`train: \`${argv.join(" ")}\` failed`);
    process.exit(4);
  }
  return done.out;
}

function tips(): Tip[] {
  const lines = must(["git", "for-each-ref", "--format=%(refname:lstrip=3)%09%(objectname)", "refs/remotes/origin"]).split("\n");
  return lines.map((line) => line.split("\t")).flatMap(([branch, sha]) => (branch === undefined || sha === undefined ? [] : [{ branch, sha }]));
}

function gatesRuns(): GatesRun[] {
  const fields = "databaseId,attempt,headBranch,headSha,event,status,conclusion,updatedAt";
  return JSON.parse(must(["gh", "run", "list", "--workflow", "gates.yml", "--limit", "400", "--json", fields])) as GatesRun[];
}

type GatesAttempt = Pick<GatesRun, "attempt" | "headSha" | "headBranch" | "status" | "conclusion">;

function readAttempt(gates: GatesRun): (GatesAttempt & { jobs: GateJob[] }) | undefined {
  const view = run(["gh", "run", "view", String(gates.databaseId), "--json", "attempt,headSha,headBranch,status,conclusion,jobs"]);
  if (!view.ok) return undefined;
  const attempt = JSON.parse(view.out) as GatesAttempt & { jobs: GateJob[] };
  const exact = attempt.headSha === gates.headSha && attempt.headBranch === gates.headBranch;
  return exact && attempt.attempt >= gates.attempt ? attempt : undefined;
}

function disconnected(job: number): boolean {
  const annotations = run(["gh", "api", "--paginate", "--slurp", `repos/{owner}/{repo}/check-runs/${job}/annotations`]);
  return annotations.ok && runnerDisconnected(JSON.parse(annotations.out) as JobAnnotation[][]);
}

function checkAttempt(gates: GatesRun, singleRun: boolean): GatesRun {
  if (gates.status !== "in_progress" && gates.conclusion !== "failure") return gates;
  const view = readAttempt(gates);
  if (view === undefined) return gates;
  const { jobs, ...attempt } = view;
  const current = { ...gates, ...attempt };
  if (current.status !== "in_progress" && current.conclusion !== "failure") return current;
  const failure = failedGate(jobs);
  if (failure === undefined) return current;
  const { failedJob, interruptedJob } = failure;
  if (singleRun && current.event === "workflow_dispatch" && current.attempt === 1 && interruptedJob !== undefined && disconnected(interruptedJob)) {
    return { ...current, failedJob, retryJob: interruptedJob };
  }
  return { ...current, failedJob };
}

function trainRuns(tip: Tip, runs: GatesRun[]): GatesRun[] {
  const exact = runs.filter((each) => each.headBranch === tip.branch && each.headSha === tip.sha);
  return exact.map((each) => checkAttempt(each, exact.length === 1));
}

function retryGate(gates: GatesRun | undefined): boolean {
  if (gates?.retryJob === undefined) return false;
  const retried = run(["gh", "run", "rerun", String(gates.databaseId), "--job", String(gates.retryJob)]);
  if (retried.ok) {
    say(`retrying required job ${gates.failedJob ?? gates.retryJob} in run ${gates.databaseId} for ${gates.headSha.slice(0, 8)} after the hosted runner disconnected`);
    return true;
  }
  // A request can race a manual retry or lose its response after GitHub accepted it.
  const latest = readAttempt(gates);
  if (latest === undefined || latest.status !== "completed" || latest.conclusion !== "failure" || latest.attempt !== gates.attempt) {
    say(`waiting for GitHub to confirm the state of run ${gates.databaseId} after the retry request`);
    return true;
  }
  say(`GitHub did not start the targeted retry of run ${gates.databaseId}; settling the failed train`);
  return false;
}

function cancelFailed(runs: GatesRun[]): void {
  for (const each of runs) {
    if (each.status !== "in_progress" || each.failedJob === undefined) continue;
    say(`required job ${each.failedJob} failed in run ${each.databaseId}: settling before the remaining jobs finish`);
    if (!run(["gh", "run", "cancel", String(each.databaseId)]).ok) say(`could not cancel run ${each.databaseId}; it may already have ended`);
  }
}

function trainNotes(): TrainNotes {
  const refused = new Map([...readNotes(REPO_ROOT, NOTES)].map(([sha, text]) => [sha, text.split("\n")[0] ?? ""]));
  return { refused, leftOut: readNotes(REPO_ROOT, LEFT_OUT) };
}

function noteLeftOut(each: LeftOut, sha: string, now: Date): void {
  if (!saveNote(REPO_ROOT, LEFT_OUT, sha, `${now.toISOString()}\n${oneLine(each.reason)}`)) console.error(`train: why ${each.branch} is left out is not saved in ${LEFT_OUT}`);
}

function refuse(tip: Tip, now: Date): void {
  const text = `${now.toISOString()}\nThe gates failed for a train that held only ${tip.branch}, merged with dev.`;
  if (!saveNote(REPO_ROOT, NOTES, tip.sha, text)) {
    console.error(`train: the refusal of ${tip.branch} is not saved in ${NOTES}; the train stays, and the next step tries again`);
    process.exit(4);
  }
  say(`${tip.branch} (${tip.sha.slice(0, 8)}) failed alone as merged with dev. It stays out until it moves or its own gates pass again.`);
}

function remove(train: Tip): boolean {
  return run(["git", "push", "--quiet", "origin", `:refs/heads/${train.branch}`]).ok;
}

function inDev(sha: string): boolean {
  return run(["git", "merge-base", "--is-ancestor", sha, `origin/${INTO}`]).ok;
}

function finish(tip: Tip): string | undefined {
  const finished = finishMerge(REPO_ROOT, `origin/${tip.branch}`, INTO);
  return "failure" in finished ? finished.failure : undefined;
}

function carryOn(): boolean {
  const rule = parseMergeRule(readFileSync(join(REPO_ROOT, "quality", "merge-rule.json"), "utf8"));
  return typeof rule !== "string" && rule.carryDocuments;
}

function movedOnlyInDocuments(base: string): boolean {
  return carryOn() && changed(REPO_ROOT, base, `origin/${INTO}`)?.every(isDocument) === true;
}

function land(train: Tip, base: string): boolean {
  const held = members(REPO_ROOT, base, train.sha);
  const names = held.map((tip) => tip.branch).join(", ");
  const moved = base !== must(["git", "rev-parse", `origin/${INTO}`]);
  const carried = moved && carryOn() ? carry(REPO_ROOT, { into: INTO, tested: train.sha, held }, { finish, isDocument }) : undefined;
  if (carried?.outcome === "again") return false;
  if (!moved && run(["git", "push", "--quiet", "origin", `${train.sha}:refs/heads/${INTO}`]).ok) {
    must(["git", "merge", "--quiet", "--ff-only", train.sha]);
    say(`landed ${held.length} branch(es) in one step, ${INTO} is ${train.sha.slice(0, 8)}: ${names}`);
  } else if (carried?.outcome === "landed") {
    say(`landed ${held.length} branch(es); ${INTO} had moved, and each file that is not a document is the one that the gates tested: ${names}`);
  } else {
    if (carried !== undefined) say(`the carry-over is refused, these are not as the gates tested them: ${carried.refused.join("; ")}`);
    say(`${INTO} moved after the train was made; the gates of the train do not count. The branches go into the next train: ${names}`);
  }
  remove(train);
  return true;
}

function settle(train: Tip, runs: GatesRun[], now: Date): Tip[] | "wait" | undefined {
  const base = must(["git", "merge-base", train.sha, `origin/${INTO}`]);
  const moved = base !== must(["git", "rev-parse", `origin/${INTO}`]);
  const attempts = trainRuns(train, runs);
  const what = verdict(train.sha, attempts);
  if (what === "wait" || (what === "land" && !land(train, base))) return "wait";
  if (what === "land") return undefined;
  const stale = moved && !movedOnlyInDocuments(base);
  if (what === "start-gates" && !stale) {
    const age = now.getTime() / 1000 - Number(must(["git", "log", "-1", "--format=%ct", train.sha]));
    if (age > YOUNG_SECONDS) must(["gh", "workflow", "run", "gates.yml", "--ref", train.branch]);
    return "wait";
  }
  if (what === "split") return split(train, base, attempts, now);
  if (what === "retry" && !stale) return retryGate(attempts[0]) ? "wait" : split(train, base, attempts, now);
  if (!remove(train)) return "wait";
  say(`the train ${train.branch} is given up (${stale ? `${INTO} moved before its gates started` : "its gates were cancelled"}); its branches go into the next train`);
}

function split(train: Tip, base: string, attempts: GatesRun[], now: Date): Tip[] | "wait" | undefined {
  const held = members(REPO_ROOT, base, train.sha);
  const [only] = held;
  // A train that goes with no refusal saved is built again with the same branch: save it first.
  if (held.length === 1 && only !== undefined) refuse(only, now);
  if (!remove(train)) return "wait";
  cancelFailed(attempts);
  if (held.length === 1) return undefined;
  say(`the gates failed for a train of ${held.length} branches; the next train holds the first half`);
  return firstHalf(held);
}

function sayWhoWaits(runs: GatesRun[], notes: TrainNotes, also: "each" | "with-a-run"): void {
  for (const each of standing(tips(), runs, notes, inDev)) {
    // An old branch that nobody pushed since the gates exist has no run; only the plan names those.
    const quiet = also === "with-a-run" && each.reason === "its gates did not run for its tip";
    if (each.reason !== undefined && !quiet) say(`${each.tip.branch} is not taken: ${each.reason}`);
  }
}

function conflictWithDev(tip: Tip): string[] {
  const tried = run(["git", "merge-tree", "--write-tree", "--name-only", "--no-messages", `origin/${INTO}`, tip.sha]);
  return tried.ok ? [] : conflictsForAHand(tried.out.split("\n").slice(1).filter((path) => path !== ""));
}

function leaveOut(each: LeftOut, sha: string | undefined, now: Date): void {
  say(`${each.branch} is left out: ${oneLine(each.reason)}. Merge origin/${INTO} into the branch and solve it there.`);
  if (sha !== undefined) noteLeftOut(each, sha, now);
}

/** A train on a `dev` that fails the documents gate holds back each branch of its batch: build none (PE-T2). */
function devFails(): boolean {
  const fault = devFault(REPO_ROOT);
  if (fault !== undefined) say(`${INTO} fails the documents gate, so no train is built and no branch is held back. The first fault: ${fault}`);
  return fault !== undefined;
}

function build(chosen: Batch, now: Date): void {
  for (const { tip, paths } of chosen.conflicts) leaveOut({ branch: tip.branch, reason: `a conflict in ${paths.join(", ")}` }, tip.sha, now);
  const wanted = chosen.taken;
  if (wanted.length === 0) return say(chosen.conflicts.length === 0 ? "no branch is ready: each is in dev, or has a reason above" : "no branch of the batch merges with dev: no train");
  const base = must(["git", "rev-parse", "HEAD"]);
  const made = stack(REPO_ROOT, wanted, finish);
  for (const each of made.leftOut) leaveOut(each, wanted.find((tip) => tip.branch === each.branch)?.sha, now);
  if (made.merged.length === 0) return say("no branch of the batch merges with dev: no train");
  const name = trainName(base, now);
  must(["git", "push", "--quiet", "origin", `HEAD:refs/heads/${name}`]);
  must(["gh", "workflow", "run", "gates.yml", "--ref", name]);
  say(`the train ${name} holds ${made.merged.length} branch(es) on ${INTO} ${base.slice(0, 8)}, and its gates are started: ${made.merged.map((tip) => tip.branch).join(", ")}`);
}

const now = new Date();
// `--plan` changes nothing, in any worktree.
if (process.argv.includes("--plan")) {
  must(["git", "fetch", "--quiet", "--prune", "origin"]);
  const listed = gatesRuns();
  for (const train of tips().filter((tip) => tip.branch.startsWith(TRAIN))) say(`${train.branch}: ${verdict(train.sha, trainRuns(train, listed))}`);
  const noted = trainNotes();
  sayWhoWaits(listed, noted, "each");
  const chosen = batch(queue(tips(), listed, noted, inDev), conflictWithDev);
  for (const { tip, paths } of chosen.conflicts) say(`${tip.branch} would be left out: a conflict with ${INTO} in ${paths.join(", ")}`);
  for (const tip of chosen.taken) say(`${tip.branch} is ready for the next train`);
  process.exit(0);
}
if (must(["git", "rev-parse", "--abbrev-ref", "HEAD"]) !== INTO) must(["git", "switch", "--quiet", INTO]);
if (must(["git", "status", "--porcelain"]) !== "") {
  console.error("train: this worktree has changes; use a clean worktree");
  process.exit(2);
}
must(["git", "fetch", "--quiet", "--prune", "origin"]);
must(["git", "merge", "--quiet", "--ff-only", `origin/${INTO}`]);
const runs = gatesRuns();
let next: Tip[] | undefined;
for (const train of tips().filter((tip) => tip.branch.startsWith(TRAIN))) {
  const settled = settle(train, runs, now);
  if (settled === "wait") {
    say(`the train ${train.branch} is on the way; nothing to do until its gates end`);
    process.exit(0);
  }
  next ??= settled;
}
if (devFails()) process.exit(3);
const current = new Map(tips().map((tip) => [tip.branch, tip.sha]));
const notes = trainNotes();
sayWhoWaits(runs, notes, "with-a-run");
const still = next?.filter((tip) => current.get(tip.branch) === tip.sha && !inDev(tip.sha));
// The half of a failed train goes again as it is; a new batch takes no branch that conflicts with `dev`.
build(still !== undefined && still.length > 0 ? { taken: still, conflicts: [] } : batch(queue(tips(), runs, notes, inDev), conflictWithDev), now);
