import { syncPolicy } from "../gate-runner/live/policy.ts";
import { afterEach, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { createHash } from "node:crypto";
import { Pilot } from "../gate-runner/pilot/store.ts";
import { MacTests } from "../gate-runner/pilot/controller.ts";
import { settings, serve } from "../gate-runner/settings/server.ts";
import { repository, revision } from "../gate-runner/live/access.ts";
import { run, scenarioForAttempt } from "../gate-runner/live/run.ts";

const stores: Pilot[] = [];
afterEach(() => { for (const store of stores.splice(0)) store.close(); });
function account() {
  const store = new Pilot(":memory:");
  stores.push(store);
  return { store, active: new Set<number>(), tasks: new MacTests(store), key: "account", folder: "",
    refresh: () => undefined, check: () => { if (stores.length === 0) throw new Error("No session"); } };
}
const mac = { id: "mac", name: "Test Mac", status: "UP", metricsStale: false, maintenance: false,
  work: { onAtMachine: true, onInHub: true, excluded: false, heldOffUntil: null } };

test("settings start off, retain exclusions and accept newly discovered hosts", () => {
  const session = account();
  expect(settings(session, {}, [mac]).enabled).toBeFalse();
  settings(session, { id: "mac", enabled: false }, [mac]);
  settings(session, { id: "account", enabled: true }, [mac]);
  const result = settings(session, {}, [mac, { ...mac, id: "new" }]);
  expect(result.hosts.map(row => row.included)).toEqual([false, true]);
  expect(() => settings(session, { id: "unknown", enabled: true }, [mac])).toThrow();
  expect(() => settings(session, { id: "account", enabled: "false" }, [mac])).toThrow();
  expect(() => settings({ ...session, check: () => { throw new Error("Different operator"); } },
    { id: "account", enabled: false }, [mac])).toThrow();
  expect(session.store.account().enabled).toBeTrue();
});

test("loopback settings require the correct operator session and exact origin", async () => {
  const session = account();
  const ui = serve(session, () => [mac]);
  try {
    const { origin, hash } = new URL(ui.url);
    const request = (site: string, token: string) => fetch(origin + "/account", {
      method: "POST", headers: { Origin: site, "X-Session": token },
      body: JSON.stringify({ id: "account", enabled: true }),
    });
    expect((await request(origin, "wrong")).status).toBe(403);
    expect((await request("https://example.org", hash.slice(1))).status).toBe(403);
    expect(session.store.account().enabled).toBeFalse();
    expect((await request(origin, hash.slice(1))).status).toBe(200);
    expect(session.store.account().enabled).toBeTrue();
  } finally { await ui.stop(); }
});

test("disposable workflow has no publication, release or push trigger", () => {
  const script = readFileSync(join(import.meta.dir, "../gate-runner/live/mac-test.yml"), "utf8");
  expect(repository).toStartWith("TheArctesian/anima-runner-lab-");
  expect(revision).toMatch(/^[a-f0-9]{40}$/);
  expect(typeof run).toBe("function");
  expect(script).toContain("github.run_attempt == 1");
  expect(script).toContain("timeout-minutes: 5");
  expect(script).toContain("contents: read");
  expect(script).not.toMatch(/pull_request|push:|secrets\.|write-all|uses:/);
  expect(script.indexOf("Wait for ownership")).toBeLessThan(script.indexOf("Compile and run"));
  expect(createHash("sha256").update(script).digest("hex")).toBe("fed170b175cffc8af456dadfa31429ec13d821abe0baaa35e5683869f5e74fb0");
});

test("live confirmation can wait out a five-minute cancellation without extending ownership", () => {
  const store = new Pilot(":memory:", 480_000);
  stores.push(store);
  store.setEnabled(true);
  const gate = { run: 1, attempt: 1, job: "macos", source: revision, base: revision, trusted: true, event: "push" };
  const guest = { id: 1, busy: false, status: "online",
    labels: ["self-hosted", "macOS", "ARM64", "anima-vm"].map(name => ({ name })) };
  const pool = { observedAt: 0, registrations: new Map([[1, mac.id]]), hosts: [mac], guests: [guest] };
  expect(store.plan(gate, pool, 0).deadline).toBe(120_000);
  expect(store.admit(gate, { id: "old", guest: 1 }, 0, pool)).toBeTrue();
  expect(store.expire(gate, 90_000)).toBeTrue();
  expect(store.heartbeat(gate, "old", 90_001)).toBeFalse();
  expect(store.finish(gate, "old", "success", 300_000)).toBeFalse();
  const proof = { guest: 1, child: "cancelled", parentActive: true, removed: true };
  expect(store.confirmStopped(gate, proof, 410_000)).toBeTrue();
  expect(store.admit(gate, { id: "new", guest: null }, 415_000)).toBeTrue();
  expect(store.finish(gate, "new", "success", 450_000)).toBeTrue();
});

test("a single guest offer cannot enrol twice under concurrent pressure", () => {
  const { store } = account();
  expect(store.takeOffer("")).toBeFalse();
  const attempts = Array.from({ length: 100 }, () => store.takeOffer("a".repeat(64)));
  expect(attempts.filter(Boolean)).toHaveLength(1);
  expect(store.takeOffer("b".repeat(64))).toBeTrue();
});

test("a handoff removes only the injected disconnect and preserves a failing test", () => {
  expect(scenarioForAttempt("interrupt", 0)).toBe("interrupt");
  expect(scenarioForAttempt("interrupt", 1)).toBe("smoke");
  expect(scenarioForAttempt("failure", 1)).toBe("failure");
  expect(scenarioForAttempt("smoke", 2)).toBe("smoke");
});

test("the hub replaces stale local settings and missing consent fails closed", () => {
  const { store } = account();
  const host = "12345678-0000-0000-0000-123456789abc";
  const apply = (excluded: string[]) => syncPolicy(store, { data: { macTestBuilders: { enabled: true, excluded } } });
  apply([host]);
  expect(store.account().excluded.has(host)).toBeTrue();
  apply([]);
  expect(store.account().excluded.size).toBe(0);
  expect(store.account().enabled).toBeTrue();
  syncPolicy(store, { errors: [{}] });
  expect(store.account().enabled).toBeFalse();
  apply(["bad"]);
  expect(store.account().enabled).toBeFalse();
});
