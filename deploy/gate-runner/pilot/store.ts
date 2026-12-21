// B8fallback. Offline controller only. Workers never receive access to this database.
import { Database } from "bun:sqlite";

export interface Gate {
  run: number;
  attempt: number;
  source: string;
  base: string;
  event: string;
  trusted: boolean;
  job: string;
}

export interface Guest {
  id: number;
  status: string;
  busy: boolean;
  labels: { name: string }[];
}

export interface Pool {
  mode?: string;
  observedAt: number;
  guests: Guest[];
  // The controller records IDs when it registers disposable guests. Labels alone are not proof.
  registered: ReadonlySet<number>;
}

type Phase = "local" | "closing" | "hosted" | "running" | "passed" | "failed" | "cancelled";
interface RecordOfGate {
  phase: Phase;
  guest: number | null;
  owner: string | null;
  deadline: number;
}

function identity(gate: Gate): string {
  if (gate.trusted !== true || gate.job !== "macos" || !["push", "workflow_dispatch", "schedule"].includes(gate.event))
    throw new Error("Only a trusted Mac gate can enter the pilot");
  if (![gate.run, gate.attempt].every(n => Number.isSafeInteger(n) && n > 0)
    || ![gate.source, gate.base].every(sha => /^[a-f0-9]{40}$/.test(sha)))
    throw new Error("Missing pinned gate identity");
  return JSON.stringify([gate.run, gate.attempt, gate.job, gate.source, gate.base, gate.event]);
}

function candidates(pool: Pool | null, now: number): number[] {
  if (pool?.mode !== "auto" || !Number.isSafeInteger(pool.observedAt)
    || pool.observedAt > now || now - pool.observedAt > 15_000) return [];
  const required = ["self-hosted", "macOS", "ARM64", "anima-vm"];
  return pool.guests.filter(g => Number.isSafeInteger(g.id) && g.id > 0 && pool.registered.has(g.id)
    && g.status === "online" && g.busy === false
    && required.every(name => g.labels.some(label => label.name === name))).map(g => g.id);
}

// A single database serves one repository. Each guest ID is good for one job only.
export class Pilot {
  private readonly db: Database;
  constructor(path: string) {
    this.db = new Database(path);
    this.db.exec(`PRAGMA busy_timeout=5000;
      CREATE TABLE IF NOT EXISTS gates (
        id TEXT PRIMARY KEY, parent TEXT UNIQUE NOT NULL, phase TEXT NOT NULL,
        guest INTEGER UNIQUE, owner TEXT UNIQUE, deadline INTEGER NOT NULL
      )`);
  }

  close() { this.db.close(); }

  state(gate: Gate) {
    return this.db.query<RecordOfGate, [string]>(
      "SELECT phase,guest,owner,deadline FROM gates WHERE id=?"
    ).get(identity(gate));
  }

  plan(gate: Gate, pool: Pool | null, now: number): RecordOfGate {
    const id = identity(gate);
    const parent = JSON.stringify([gate.run, gate.attempt, gate.job]);
    return this.db.transaction(() => {
      const prior = this.state(gate);
      if (prior) return prior;
      const guest = candidates(pool, now).find(n => !this.db.query("SELECT 1 FROM gates WHERE guest=?").get(n));
      const phase = guest === undefined ? "hosted" : "local";
      const deadline = now + 120_000;
      this.db.run("INSERT INTO gates(id,parent,phase,guest,deadline) VALUES(?,?,?,?,?)",
        [id, parent, phase, guest ?? null, deadline]);
      return { phase, guest: guest ?? null, owner: null, deadline } as RecordOfGate;
    }).immediate();
  }

  // A new, authenticated attempt ID for every worker. Only the successful caller may start tests.
  admit(gate: Gate, worker: { id: string; guest: number | null }, now: number) {
    if (!worker.id || !Number.isSafeInteger(now)) return false;
    return this.db.run(`UPDATE gates SET phase='running', owner=? WHERE id=? AND
      ((phase='local' AND guest=? AND ?<deadline) OR (phase='hosted' AND ? IS NULL))`,
    [worker.id, identity(gate), worker.guest, now, worker.guest]).changes === 1;
  }

  expire(gate: Gate, now: number) {
    return this.db.run("UPDATE gates SET phase='closing' WHERE id=? AND phase='local' AND deadline<=?",
      [identity(gate), now]).changes === 1;
  }

  // Only the controller calls this after checking the isolated child and its live parent.
  confirmStopped(gate: Gate, guest: number, child: string, parentActive: boolean) {
    if (parentActive !== true || child !== "cancelled") return false;
    return this.db.run("UPDATE gates SET phase='hosted' WHERE id=? AND guest=? AND phase='closing'",
      [identity(gate), guest]).changes === 1;
  }

  finish(gate: Gate, owner: string, result: "success" | "failure") {
    return this.db.run("UPDATE gates SET phase=? WHERE id=? AND phase='running' AND owner=?",
      [result === "success" ? "passed" : "failed", identity(gate), owner]).changes === 1;
  }

  stop(gate: Gate, reason: "cancelled" | "failed") {
    return this.db.run("UPDATE gates SET phase=? WHERE id=? AND phase IN ('local','hosted','closing','running')",
      [reason, identity(gate)]).changes === 1;
  }
}
