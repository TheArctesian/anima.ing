// B8placement. One controller per account and repository. Workers never receive access to this database.
import { Database } from "bun:sqlite";
import { eligible, fresh, type Inventory } from "./placement.ts";

export interface Gate {
  run: number;
  attempt: number;
  source: string;
  base: string;
  event: string;
  trusted: boolean;
  job: string;
}

type Phase = "local" | "lost" | "closing" | "hosted" | "running" | "passed" | "failed" | "cancelled";
interface RecordOfGate {
  phase: Phase;
  guest: number | null;
  owner: string | null;
  deadline: number;
  losses: number;
  host: string | null;
}

function identity(gate: Gate): string {
  if (gate.trusted !== true || gate.job !== "macos" || !["push", "workflow_dispatch", "schedule"].includes(gate.event))
    throw new Error("Only a trusted Mac gate can enter the pilot");
  if (![gate.run, gate.attempt].every(n => Number.isSafeInteger(n) && n > 0)
    || ![gate.source, gate.base].every(sha => /^[a-f0-9]{40}$/.test(sha)))
    throw new Error("Missing pinned gate identity");
  return JSON.stringify([gate.run, gate.attempt, gate.job, gate.source, gate.base, gate.event]);
}

// A single database serves one repository. Each guest ID is good for one job only.
export class Pilot {
  private readonly db: Database;
  constructor(path: string, private readonly confirmationMs = 120_000) {
    this.db = new Database(path);
    this.db.exec(`PRAGMA busy_timeout=5000;
      CREATE TABLE IF NOT EXISTS policy (enabled INTEGER NOT NULL);
      CREATE TABLE IF NOT EXISTS excluded (host TEXT PRIMARY KEY);
      CREATE TABLE IF NOT EXISTS used (guest INTEGER PRIMARY KEY, gate TEXT NOT NULL, host TEXT NOT NULL);
      CREATE TABLE IF NOT EXISTS offers (ticket TEXT PRIMARY KEY);
      CREATE TABLE IF NOT EXISTS registered (guest INTEGER PRIMARY KEY, host TEXT NOT NULL);
      CREATE TABLE IF NOT EXISTS workers (owner TEXT PRIMARY KEY);
      CREATE TABLE IF NOT EXISTS placements (
        id TEXT PRIMARY KEY, parent TEXT UNIQUE NOT NULL, phase TEXT NOT NULL,
        guest INTEGER UNIQUE, owner TEXT UNIQUE, deadline INTEGER NOT NULL, host TEXT, losses INTEGER NOT NULL DEFAULT 0
      )`);
  }

  close() { this.db.close(); }

  state(gate: Gate) {
    return this.db.query<RecordOfGate, [string]>(
      "SELECT phase,guest,owner,deadline,host,losses FROM placements WHERE id=?"
    ).get(identity(gate));
  }

  // An offer belongs to exactly one disposable VM. Competing requests must look elsewhere.
  takeOffer(ticket: string) {
    return /^[a-f0-9]{64}$/.test(ticket)
      && this.db.run("INSERT OR IGNORE INTO offers VALUES(?)", [ticket]).changes === 1;
  }

  // Called only by the registration controller with the authenticated Anima device ID.
  registered(guest: number, host: string) {
    if (!Number.isSafeInteger(guest) || guest <= 0 || !host) return false;
    return this.db.run("INSERT OR IGNORE INTO registered VALUES(?,?)", [guest, host]).changes === 1;
  }

  bindings() {
    const rows = this.db.query<{ guest: number; host: string }, []>("SELECT guest,host FROM registered").all();
    return new Map(rows.map(row => [row.guest, row.host]));
  }

  syncAccount(enabled: boolean, exclusions: Set<string>) {
    this.db.transaction(() => {
      const before = this.account();
      if (enabled !== before.enabled) this.setEnabled(enabled);
      for (const id of before.excluded) if (!exclusions.has(id)) this.exclude(id, false);
      for (const id of exclusions) if (!before.excluded.has(id)) this.exclude(id, true);
    }).immediate();
  }

  setEnabled(enabled: boolean) {
    this.db.transaction(() => {
      this.db.run("DELETE FROM policy");
      this.db.run("INSERT INTO policy VALUES(?)", [Number(enabled)]);
      if (!enabled) this.revoke(null);
    }).immediate();
  }

  exclude(host: string, excluded: boolean) {
    this.db.transaction(() => {
      if (!excluded) this.db.run("DELETE FROM excluded WHERE host=?", [host]);
      else {
        this.db.run("INSERT OR IGNORE INTO excluded VALUES(?)", [host]);
        this.revoke(host);
      }
    }).immediate();
  }

  private revoke(host: string | null) {
    this.db.run(`UPDATE placements SET phase='cancelled' WHERE host IS NOT NULL
      AND (? IS NULL OR host=?) AND phase IN ('local','running','lost','closing')`, [host, host]);
  }

  account() {
    const enabled = Boolean(this.db.query("SELECT 1 FROM policy WHERE enabled=1").get());
    const rows = this.db.query<{ host: string }, []>("SELECT host FROM excluded").all();
    return { enabled, excluded: new Set(rows.map(row => row.host)) };
  }

  private reserve(id: string, pool: Inventory | null, now: number) {
    for (const candidate of eligible(pool, this.account(), now)) {
      const { guest, host } = candidate;
      if (this.db.query("SELECT 1 FROM used WHERE guest=? OR (gate=? AND host=?)").get(guest, id, host)) continue;
      this.db.run("INSERT INTO used VALUES(?,?,?)", [guest, id, host]);
      return { phase: "local", guest, host } as const;
    }
    return { phase: "hosted", guest: null, host: null } as const;
  }

  plan(gate: Gate, pool: Inventory | null, now: number): RecordOfGate {
    const id = identity(gate);
    const parent = JSON.stringify([gate.run, gate.attempt, gate.job]);
    return this.db.transaction(() => {
      const prior = this.state(gate);
      if (prior) return prior;
      const route = this.reserve(id, pool, now);
      const deadline = now + 120_000;
      this.db.run("INSERT INTO placements(id,parent,phase,guest,host,deadline) VALUES(?,?,?,?,?,?)",
        [id, parent, route.phase, route.guest, route.host, deadline]);
      return { ...route, owner: null, losses: 0, deadline };
    }).immediate();
  }

  // Recheck eligibility at start. The selected guest can now be busy with this very job.
  private allowed(row: RecordOfGate, pool: Inventory | null, now: number) {
    if (row.phase === "hosted") return true;
    if (!fresh(pool, now)) return false;
    const guests = pool.guests.filter(g => g.id === row.guest).map(g => ({ ...g, busy: false }));
    return eligible({ ...pool, guests }, this.account(), now).some(candidate => candidate.host === row.host);
  }

  admit(gate: Gate, worker: { id: string; guest: number | null }, now: number, pool: Inventory | null = null) {
    return this.db.transaction(() => {
      const row = this.state(gate);
      if (!row || !worker.id || worker.guest !== row.guest || !Number.isSafeInteger(now)
        || !["local", "hosted"].includes(row.phase) || now >= row.deadline || !this.allowed(row, pool, now)) return false;
      if (!this.db.run("INSERT OR IGNORE INTO workers VALUES(?)", [worker.id]).changes) return false;
      this.db.run("UPDATE placements SET phase='running', owner=?, deadline=? WHERE id=?",
        [worker.id, now + 90_000, identity(gate)]);
      return true;
    }).immediate();
  }

  heartbeat(gate: Gate, owner: string, now: number) {
    return this.db.run(`UPDATE placements SET deadline=max(deadline,?)
      WHERE id=? AND phase='running' AND owner=? AND deadline>?`,
    [now + 90_000, identity(gate), owner, now]).changes === 1;
  }

  // Only an isolated, read-only test gate may replace a lost worker. Never replay its JIT configuration.
  expire(gate: Gate, now: number) {
    return this.db.run(`UPDATE placements SET phase=CASE
        WHEN phase='hosted' OR phase IN ('closing','lost') THEN 'failed'
        WHEN phase='local' THEN 'closing'
        WHEN losses>=2 OR guest IS NULL THEN 'failed'
        ELSE 'lost' END,
      losses=losses+(phase='running'), deadline=?
      WHERE id=? AND phase IN ('local','hosted','running','lost','closing') AND deadline<=?`,
    [now + this.confirmationMs, identity(gate), now]).changes === 1;
  }

  // A controller must verify terminal cancellation and teardown of the exact guest, never the parent.
  confirmStopped(gate: Gate, proof: { guest: number; child: string; parentActive: boolean; removed: boolean },
    now: number, pool: Inventory | null = null) {
    if (proof.parentActive !== true || proof.removed !== true || proof.child !== "cancelled") return false;
    return this.db.transaction(() => {
      const row = this.state(gate);
      if (!row || row.guest !== proof.guest || row.deadline <= now || !["lost", "closing"].includes(row.phase)) return false;
      const route = this.reserve(identity(gate), row.phase === "lost" ? pool : null, now);
      this.db.run("UPDATE placements SET phase=?,guest=?,host=?,owner=NULL,deadline=? WHERE id=?",
        [route.phase, route.guest, route.host, now + 120_000, identity(gate)]);
      return true;
    }).immediate();
  }

  finish(gate: Gate, owner: string, result: "success" | "failure", now: number) {
    return this.db.run("UPDATE placements SET phase=? WHERE id=? AND phase='running' AND owner=? AND deadline>?",
      [result === "success" ? "passed" : "failed", identity(gate), owner, now]).changes === 1;
  }

  stop(gate: Gate, reason: "cancelled" | "failed") {
    const parent = JSON.stringify([gate.run, gate.attempt, gate.job]);
    return this.db.run(`INSERT INTO placements(id,parent,phase,deadline) VALUES(?,?,?,0)
      ON CONFLICT(id) DO UPDATE SET phase=excluded.phase
      WHERE placements.phase IN ('local','hosted','closing','running','lost')`,
    [identity(gate), parent, reason]).changes === 1;
  }
}
