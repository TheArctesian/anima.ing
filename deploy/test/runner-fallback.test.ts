import { afterEach, expect, test } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { Pilot, type Gate } from "../gate-runner/pilot/store.ts";

import type { Inventory } from "../gate-runner/pilot/placement.ts";

const gate: Gate = { run: 1, attempt: 1, source: "a".repeat(40), base: "b".repeat(40),
  event: "push", trusted: true, job: "macos" };
const guest = { id: 4, status: "online", busy: false,
  labels: ["self-hosted", "macOS", "ARM64", "anima-vm"].map(name => ({ name })) };
const host = { id: "mac", status: "UP", maintenance: false, metricsStale: false,
  work: { onAtMachine: true, onInHub: true, excluded: false, heldOffUntil: null } };
const pool: Inventory = { observedAt: 0, hosts: [host], guests: [guest], registrations: new Map([[4, "mac"]]) };
const proof = { guest: 4, child: "cancelled", parentActive: true, removed: true };
const local = { id: "local", guest: 4 };
const hosted = { id: "hosted", guest: null };
const stores: Pilot[] = [];
function open(path = ":memory:") {
  const store = new Pilot(path);
  store.setEnabled(true);
  stores.push(store);
  return store;
}
afterEach(() => { for (const store of stores.splice(0)) store.close(); });

test("unknown, stale, unregistered, incompatible and busy pools select GitHub immediately", () => {
  const cases = [null, { ...pool, hosts: [] }, { ...pool, hosts: [{ ...host, work: null }] },
    { ...pool, registrations: new Map<number, string>() }, { ...pool, observedAt: -15_001 },
    { ...pool, observedAt: 1 }, { ...pool, guests: [] },
    ...[{ busy: true }, { status: "offline" }, { labels: guest.labels.slice(1) },
      { labels: guest.labels.slice(0, -1) }].map(change => ({ ...pool, guests: [{ ...guest, ...change }] }))];
  for (const input of cases) {
    const store = open();
    expect(store.plan(gate, input, 0).phase).toBe("hosted");
    expect(store.admit(gate, local, 0)).toBeFalse();
    expect(store.admit(gate, hosted, 0)).toBeTrue();
  }
});

test("trust boundaries and immutable source, base, run and attempt", () => {
  const store = open();
  for (const change of [{ trusted: false }, { event: "pull_request" }, { event: "pull_request_target" },
    { job: "publish" }, { job: "sign" }, { source: "dev" }, { attempt: 0 }])
    expect(() => store.plan({ ...gate, ...change }, pool, 0)).toThrow();
  store.plan(gate, pool, 0);
  expect(() => store.plan({ ...gate, base: gate.source }, pool, 1)).toThrow();
  expect(store.admit(gate, { ...local, guest: 7 }, 1, pool)).toBeFalse();
  expect(store.admit(gate, local, 2, pool)).toBeTrue();
  for (const change of [{ source: gate.base }, { base: gate.source }, { attempt: 2 }, { run: 3 }])
    expect(store.finish({ ...gate, ...change }, local.id, "success", 3)).toBeFalse();
  expect(store.finish(gate, hosted.id, "success", 3)).toBeFalse();
  expect(store.finish(gate, local.id, "failure", 3)).toBeTrue();
  expect(store.expire(gate, 130_000)).toBeFalse();
  expect(store.admit(gate, hosted, 130_001)).toBeFalse();
  expect(store.plan(gate, null, 130_002).phase).toBe("failed");
});

test("only confirmed cancellation of the expired guest permits a hosted attempt", () => {
  const store = open();
  store.plan(gate, pool, 0);
  expect(store.expire(gate, 119_999)).toBeFalse();
  expect(store.admit(gate, local, 120_000, { ...pool, observedAt: 120_000 })).toBeFalse();
  expect(store.expire(gate, 120_000)).toBeTrue();
  for (const state of ["accepted", "running", "unknown", "success", "failure"])
    expect(store.confirmStopped(gate, { ...proof, child: state }, 120_001)).toBeFalse();
  expect(store.confirmStopped(gate, { ...proof, guest: 7 }, 120_001)).toBeFalse();
  expect(store.confirmStopped(gate, { ...proof, parentActive: false }, 120_001)).toBeFalse();
  expect(store.admit(gate, hosted, 130_000)).toBeFalse();
  expect(store.confirmStopped(gate, proof, 120_001)).toBeTrue();
  expect(store.confirmStopped(gate, proof, 120_001)).toBeFalse();
  expect(store.admit(gate, hosted, 130_001)).toBeTrue();
  expect(store.finish(gate, hosted.id, "success", 130_002)).toBeTrue();
  expect(store.state(gate)?.phase).toBe("passed");
});

test("a restart preserves reservations and cancellation", () => {
  const folder = mkdtempSync(join(tmpdir(), "runner-pilot-"));
  try {
    const path = join(folder, "pilot.sqlite");
    const first = new Pilot(path);
    first.setEnabled(true);
    first.plan(gate, pool, 0);
    first.close();
    const second = new Pilot(path);
    try {
      expect(second.plan(gate, pool, 50).deadline).toBe(120_000);
      expect(second.plan({ ...gate, run: 2 }, pool, 50).phase).toBe("hosted");
      second.expire(gate, 120_000);
      second.stop(gate, "cancelled");
      expect(second.confirmStopped(gate, proof, 120_001)).toBeFalse();
      expect(second.admit(gate, hosted, 120_002)).toBeFalse();
    } finally { second.close(); }
  } finally { rmSync(folder, { recursive: true, force: true }); }
});

test("all 5040 orders of timeout, cancellation, two deliveries per worker and stop admit at most one", () => {
  const store = open();
  let count = 0;
  function explore(order: string, remaining: string) {
    if (remaining) {
      for (const step of remaining) explore(order + step, remaining.replace(step, ""));
      return;
    }
    const key = { ...gate, run: ++count };
    const id = count + 10;
    const inventory = { ...pool, registrations: new Map([[id, "mac"]]), guests: [{ ...guest, id }] };
    store.plan(key, inventory, 0);
    const starts: string[] = [];
    for (const step of order) {
      if (step === "T") store.expire(key, 120_000);
      else if (step === "C") store.confirmStopped(key, { ...proof, guest: id }, 120_001);
      else if (step === "X") store.stop(key, "cancelled");
      else if (store.admit(key, { id: order + step, guest: "AB".includes(step) ? id : null }, 119_999, { ...inventory, observedAt: 119_999 }))
        starts.push(step);
    }
    expect(starts.length, order).toBeLessThanOrEqual(1);
    expect(store.state(key)?.phase).toBe("cancelled");
  }
  explore("", "TCXABDE");
  expect(count).toBe(5040);
});

test("eight independent processes compete for 100 jobs in the same database", async () => {
  const folder = mkdtempSync(join(tmpdir(), "runner-race-"));
  const path = join(folder, "pilot.sqlite");
  const store = new Pilot(path);
  try {
    for (let run = 1; run <= 100; run++) store.plan({ ...gate, run }, null, 0);
    const modulePath = join(import.meta.dir, "../gate-runner/pilot/store.ts");
    const workers = Array.from({ length: 8 }, (_, index) => Bun.spawn({
      cmd: [process.execPath, "-e", `
        import { Pilot } from ${JSON.stringify(modulePath)};
        const store = new Pilot(${JSON.stringify(path)});
        let wins = 0;
        for (let n = 0; n < 100; n++) {
          const run = (n + ${index} * 13) % 100 + 1;
          const id = "${index}-" + run;
          if (store.admit({ ...${JSON.stringify(gate)}, run }, { id, guest: null }, 1)) wins++;
        }
        store.close();
        console.log(wins);
      `],
      stdout: "pipe", stderr: "inherit",
    }));
    const totals = await Promise.all(workers.map(async worker => {
      const output = await new Response(worker.stdout).text();
      return { code: await worker.exited, wins: Number(output) };
    }));
    expect(totals.every(({ code }) => code === 0)).toBeTrue();
    expect(totals.reduce((sum, { wins }) => sum + wins, 0)).toBe(100);
    for (let run = 1; run <= 100; run++) expect(store.state({ ...gate, run })?.phase).toBe("running");
  } finally {
    store.close();
    rmSync(folder, { recursive: true, force: true });
  }
});
