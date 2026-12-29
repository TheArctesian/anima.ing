import { snapshot } from "./inventory.ts";
import { Pilot, type Gate } from "./store.ts";

// One instance on the Anima side, independent of the target workstation.
// Only trusted controller events cross this boundary. No workflow supplies runner IDs or host policy.
export class MacTests {
  constructor(
    private readonly store: Pilot,
    private readonly inventory = snapshot,
    private readonly clock = Date.now,
  ) {}

  request(gate: Gate) {
    const prior = this.store.state(gate);
    if (prior) return prior;
    const pool = this.inventory(this.store.bindings());
    return this.store.plan(gate, pool, this.clock());
  }

  start(gate: Gate, worker: { id: string; guest: number | null }) {
    const pool = worker.guest === null ? null : this.inventory(this.store.bindings());
    return this.store.admit(gate, worker, this.clock(), pool);
  }

  // Poll even after restart. Repeat the same cancellation intent until reconciled or timed out.
  check(gate: Gate, parentActive: boolean) {
    if (!parentActive) this.store.stop(gate, "cancelled");
    else this.store.expire(gate, this.clock());
    const row = this.store.state(gate);
    if (row?.phase === "lost" || row?.phase === "closing") {
      return { action: "cancel-child", guest: row.guest, owner: row.owner } as const;
    }
    return { action: row?.phase ?? "unknown" } as const;
  }

  stopped(gate: Gate, proof: Parameters<Pilot["confirmStopped"]>[1]) {
    if (!proof.parentActive) {
      this.store.stop(gate, "cancelled");
      return false;
    }
    const row = this.store.state(gate);
    if (!row || row.guest !== proof.guest) return false;
    const pool = row.phase === "lost" ? this.inventory(this.store.bindings()) : null;
    return this.store.confirmStopped(gate, proof, this.clock(), pool);
  }
}
