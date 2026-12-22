import { randomInt } from "node:crypto";
import { eligible } from "../pilot/placement.ts";
import { snapshot } from "../pilot/inventory.ts";
import type { Gate } from "../pilot/store.ts";
import { openAccount, repository, revision, verifyRepo, type Session } from "./access.ts";
import { enrol, removed, removeGuest, type Binding } from "./enrol.ts";
import { cancel, grant, inspect, type Child, type Scenario } from "./github.ts";
import { send } from "./journal.ts";

async function warm(session: Session, binding: Binding) {
  for (let i = 0; i < 24; i++) {
    const pool = snapshot(session.store.bindings(), repository);
    if (eligible(pool, session.store.account(), Date.now()).some(g => g.guest === binding.id)) return true;
    await Bun.sleep(2000);
  }
  return false;
}

async function acquire(session: Session, avoid: Set<string>) {
  const binding = enrol(session, avoid);
  if (!binding) return null;
  try {
    if (await warm(session, binding)) {
      session.active.add(binding.id);
      avoid.add(binding.host);
      return binding;
    }
    removeGuest(binding);
    return null;
  } catch (error) {
    removeGuest(binding);
    throw error;
  }
}

function checkWorker(job: Record<string, unknown>, binding: Binding | null) {
  if (binding) return job.runner_id === binding.id && job.runner_name === binding.label;
  return typeof job.runner_name === "string" && job.runner_name.startsWith("GitHub Actions");
}

function grantWorker(session: Session, gate: Gate, child: Child, binding: Binding | null) {
  const id = String(child.run);
  if (!session.tasks.start(gate, { id, guest: binding?.id ?? null })) throw new Error("Admission refused");
  grant(child);
  console.log("Admitted", child.run);
}

function online(session: Session, binding: Binding | null) {
  if (!binding) return true;
  const pool = snapshot(session.store.bindings(), repository);
  return pool?.guests.some(g => g.id === binding.id && g.status === "online" && g.busy)
    && !removed(binding);
}

function complete(session: Session, gate: Gate, owner: string, status: ReturnType<typeof inspect>) {
  const success = status.result === "success" && status.job?.conclusion === "success";
  const result = success ? "success" : "failure";
  if (!session.store.finish(gate, owner, result, Date.now())) throw new Error("Unowned completion");
  return success ? "passed" as const : "failed" as const;
}

async function monitor(session: Session, gate: Gate, child: Child, binding: Binding | null) {
  const owner = String(child.run);
  let admitted = false;
  while (true) {
    await Bun.sleep(2500);
    if (binding) session.refresh();
    else session.check();
    const status = inspect(child);
    const action = session.tasks.check(gate, true).action;
    if (action === "cancelled" || action === "failed") throw new Error("Parent closed");
    if (status.complete) return complete(session, gate, owner, status);
    if (action === "cancel-child") return "lost";
    if (status.job?.status !== "in_progress") continue;
    if (!checkWorker(status.job, binding)) throw new Error("Unexpected worker");
    if (!admitted) {
      grantWorker(session, gate, child, binding);
      admitted = true;
    } else if (online(session, binding)) {
      session.store.heartbeat(gate, owner, Date.now());
    }
  }
}

async function retire(session: Session, binding: Binding, child: Child) {
  if (!await cancel(child)) throw new Error("Child cancellation unverified");
  removeGuest(binding);
  session.active.delete(binding.id);
  for (let i = 0; i < 4; i++) {
    session.check();
    if (removed(binding)) return;
    await Bun.sleep(1500);
  }
  throw new Error("Could not establish safe handoff");
}

function destination(session: Session, gate: Gate, binding: Binding | null) {
  const route = session.tasks.request(gate);
  if (route.phase === "hosted") return null;
  if (route.phase !== "local" || !binding || route.guest !== binding.id) throw new Error("Unavailable route");
  return binding;
}

// A handoff drops only the injected disconnect. Preserve the test's expected behaviour.
export function scenarioForAttempt(scenario: Scenario, attempt: number): Scenario {
  return attempt > 0 && scenario === "interrupt" ? "smoke" : scenario;
}

export async function run(session: Session, scenario: Scenario, parent: number) {
  const gate = { run: parent, attempt: 1, source: revision, base: revision, event: "workflow_dispatch", trusted: true, job: "macos" };
  verifyRepo();
  if (session.store.state(gate)) throw new Error("Existing parent. Never replay");
  const avoid = new Set<string>();
  let binding = await acquire(session, avoid);
  let child: Child | null = null;
  try {

    for (let attempt = 0; attempt < 3; attempt++) {
      const local = destination(session, gate, binding);
      child = send(session, parent, local?.label ?? "macos-15", scenarioForAttempt(scenario, attempt));
      console.log("Dispatched", child.run, local ? "local" : "hosted");
      const result = await monitor(session, gate, child, local);
      if (result !== "lost") return result;
      if (!local) throw new Error("Hosted worker lost");
      console.log("Closing lost child", child.run);
      const lost = child;
      child = null;
      await retire(session, local, lost);
      binding = session.store.state(gate)?.phase === "lost" ? await acquire(session, avoid) : null;
      const proof = { guest: local.id, parentActive: true, child: "cancelled", removed: true };
      if (!session.tasks.stopped(gate, proof)) throw new Error("Handoff refused");
    }
    throw new Error("Retry limit reached");
  } catch (error) {
    session.store.stop(gate, "failed");
    if (child) await cancel(child);
    throw error;
  } finally {
    if (binding) { session.active.delete(binding.id); removeGuest(binding); }
  }
}

if (import.meta.main) {
  const scenario = Bun.argv[2] ?? "smoke";
  if (scenario !== "smoke" && scenario !== "failure" && scenario !== "interrupt") throw new Error("Unknown scenario");
  const session = openAccount();
  try {
    const result = await run(session, scenario, randomInt(1, 2 ** 46));
    console.log("Gate", result);
    if (result !== "passed") process.exitCode = 1;
  } finally { session.store.close(); }
}
