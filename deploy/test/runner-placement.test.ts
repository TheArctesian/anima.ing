import { afterEach, expect, test } from "bun:test";
import { MacTests } from "../gate-runner/pilot/controller.ts";
import { macs } from "../gate-runner/pilot/inventory.ts";
import { Pilot } from "../gate-runner/pilot/store.ts";

const gate = { run: 8, attempt: 1, source: "a".repeat(40), base: "b".repeat(40),
  event: "push", job: "macos", trusted: true };
const work = { onAtMachine: true, onInHub: true, excluded: false, heldOffUntil: null };
const host = { id: "A", status: "UP", maintenance: false, metricsStale: false, work };
const labels = ["self-hosted", "macOS", "ARM64", "anima-vm"].map(name => ({ name }));
const worker = { id: "worker-one", guest: 1 };
const stopped = { guest: 1, removed: true, child: "cancelled", parentActive: true };
const stores: Pilot[] = [];
afterEach(() => { for (const store of stores.splice(0)) store.close(); });

function setup(ids = ["A", "A", "B"]) {
  const store = new Pilot(":memory:");
  stores.push(store);
  let now = 0;
  const hosts = Array.from(new Set(ids), id => ({ ...host, id }));
  const guests = ids.map((_, n) => ({ id: n + 1, status: "online", busy: false, labels }));
  const controller = new MacTests(store, registrations => ({ hosts, guests, registrations, observedAt: now }), () => now);
  return { store, controller, hosts, guests, tick(ms: number) { now += ms; },
    enable() {
      store.setEnabled(true);
      ids.forEach((id, n) => store.registered(n + 1, id));
    } };
}

test("Anima reads compatible hosts from a complete hub response only", () => {
  const devices = { edges: [{ node: host }], pageInfo: { hasNextPage: false } };
  const capabilities = [{ device: { id: "A" }, architecture: "aarch64", os: "macos" }];
  const data = { devices, capabilities };
  expect(macs({ data })).toEqual([host]);
  expect(macs({ data, errors: [{}] })).toBeNull();
  expect(macs({ data: { ...data, devices: { ...devices, pageInfo: { hasNextPage: true } } } })).toBeNull();
  expect(macs({ data: { ...data, capabilities: [] } })).toEqual([]);
  expect(macs({ data: { ...data, devices: { ...devices, edges: [{ node: host }, { node: host }] } } })).toBeNull();
});

test("account opt-in covers future hosts, keeps exclusions and never trusts labels alone", () => {
  const { controller, store, hosts, guests } = setup(["A"]);
  expect(controller.request(gate).phase).toBe("hosted");
  store.setEnabled(true);
  expect(controller.request({ ...gate, run: 9 }).phase).toBe("hosted");
  store.registered(1, "A");
  expect(store.registered(1, "B")).toBeFalse();
  store.exclude("A", true);
  store.setEnabled(false);
  store.setEnabled(true);
  hosts.push({ ...host, id: "B" });
  guests.push({ id: 2, labels, status: "online", busy: false });
  store.registered(2, "B");
  expect(controller.request({ ...gate, run: 10 }).host).toBe("B");
  store.exclude("A", false);
  expect(controller.request({ ...gate, run: 11 }).host).toBe("A");
});

test("exclude, hub hold, stale metrics, offline and disabled work prevent a queued start", () => {
  for (const change of [{ maintenance: true }, { metricsStale: true }, { status: "DOWN" },
    { work: { ...work, excluded: true } }, { work: { ...work, onInHub: false } },
    { work: { ...work, onAtMachine: false } }]) {
    const { controller, enable, hosts } = setup();
    enable();
    expect(controller.request(gate).host).toBe("A");
    hosts[0] = { ...host, ...change };
    expect(controller.start(gate, worker)).toBeFalse();
  }
});

test("lost Mac gets a new isolated child on a different machine after fencing and teardown", () => {
  const { controller, store, tick, enable } = setup();
  enable();
  expect(controller.request(gate).host).toBe("A");
  expect(controller.start(gate, worker)).toBeTrue();
  tick(60_000);
  expect(store.heartbeat(gate, worker.id, 60_000)).toBeTrue();
  tick(89_999);
  expect(controller.check(gate, true).action).toBe("running");
  tick(1);
  expect(store.finish(gate, worker.id, "success", 150_000)).toBeFalse();
  expect(store.heartbeat(gate, worker.id, 150_000)).toBeFalse();
  expect(controller.check(gate, true)).toEqual({ action: "cancel-child", guest: 1, owner: worker.id });
  expect(controller.stopped(gate, { ...stopped, removed: false })).toBeFalse();
  expect(controller.stopped(gate, { ...stopped, child: "failure" })).toBeFalse();
  expect(controller.stopped(gate, stopped)).toBeTrue();
  expect(controller.stopped(gate, stopped)).toBeFalse();
  expect(controller.request(gate).host).toBe("B");
  expect(controller.start(gate, { id: worker.id, guest: 3 })).toBeFalse();
  expect(controller.start(gate, { id: "replacement", guest: 3 })).toBeTrue();
  expect(store.finish(gate, worker.id, "success", 150_030)).toBeFalse();
  expect(store.finish(gate, "replacement", "success", 150_040)).toBeTrue();
});

test("no spare host hands off to GitHub, and a failed test stays failed", () => {
  const { controller, store, tick, enable } = setup(["A", "A"]);
  enable();
  controller.request(gate);
  controller.start(gate, worker);
  tick(90_000);
  controller.check(gate, true);
  expect(controller.stopped(gate, stopped)).toBeTrue();
  expect(controller.request(gate).phase).toBe("hosted");
  expect(controller.start(gate, { id: "github", guest: null })).toBeTrue();
  expect(store.finish(gate, "github", "failure", 90_005)).toBeTrue();
  tick(180_000);
  expect(controller.check(gate, true).action).toBe("failed");
});

test("three lost attempts exhaust the parent and never start a fourth", () => {
  const { controller, store, tick, enable } = setup(["A", "B", "C", "D"]);
  enable();
  for (const guest of [1, 2, 3]) {
    expect(controller.request(gate).guest).toBe(guest);
    expect(controller.start(gate, { id: String(guest), guest })).toBeTrue();
    tick(90_000);
    controller.check(gate, true);
    expect(controller.stopped(gate, { ...stopped, guest })).toBe(guest < 3);
  }
  expect(store.state(gate)).toMatchObject({ losses: 3, phase: "failed" });
});

test("operator veto survives restart of scheduling and stops late delivery", () => {
  for (const action of ["parent", "account", "exclude", "unknown"]) {
    const { controller, store, tick, enable } = setup();
    enable();
    if (action === "parent") controller.check(gate, false);
    controller.request(gate);
    if (action === "account") store.setEnabled(false);
    if (action === "exclude") store.exclude("A", true);
    if (action === "unknown") {
      tick(120_000);
      controller.check(gate, true);
      tick(120_000);
      expect(controller.check(gate, true).action).toBe("failed");
    }
    expect(controller.start(gate, worker)).toBeFalse();
    expect(controller.stopped(gate, stopped)).toBeFalse();
  }
});
