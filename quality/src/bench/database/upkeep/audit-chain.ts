// D14: the two reads of the daily check of the audit chain, in the database alone: the walk of the links with their entries, and the look
// for an entry without a link. G15 times the hub, which hashes each row. Use it on `--fleet fleet_empty --seed audit:73000`.
import { numberOf } from "../../arguments.ts";
import type { Command } from "../../command.ts";
import { BenchError, benchContext } from "../../hub/runs.ts";
import { openFleet } from "../../hub/session.ts";
import { plant } from "../../hub/seeds/seed.ts";
import { psql, removeClone } from "../../postgres.ts";
import { record } from "../../run-record.ts";
import { summarise } from "../../samples.ts";
import { planOf, type Plan } from "./plan.ts";

/** The statements of `walk` in crates/hub/src/fleet/events/store/chain.rs. */
const WALK = `SELECT c.seq, c.entry_id, c.entry_at, c.previous, c.hash, a.id, a.at, a.operator_id, a.operator_name, a.action, a.target_type,
    a.target_id, a.client_addr, a.change, a.actor_kind, a.token_kind, a.api_key_name
  FROM events.audit_chain c LEFT JOIN events.audit_log a ON a.id = c.entry_id ORDER BY c.seq`;
const UNLINKED = `SELECT a.id, a.at FROM events.audit_log a
  WHERE NOT EXISTS (SELECT FROM events.audit_chain c WHERE c.entry_id = a.id) ORDER BY a.at, a.id LIMIT 1`;

export const auditChain: Command = (root, args) => {
  const context = benchContext(root, args, 0);
  const { server, database } = openFleet(context.fleet, true);
  process.on("exit", () => removeClone(server));
  plant(server, database, context.seeds);
  const links = Number(psql(server, database, "SELECT count(*) FROM events.audit_chain;").trim());
  if (links === 0) throw new BenchError("the audit chain is empty: give --seed audit:<rows>");
  const explain = (sql: string): Plan =>
    planOf(psql({ ...server, user: "anima_hub" }, database, `EXPLAIN (ANALYZE, BUFFERS, TIMING OFF, FORMAT JSON) ${sql};`));
  const rounds = Array.from({ length: numberOf(args, "--rounds", 5) }, () => {
    const [walk, unlinked] = [explain(WALK), explain(UNLINKED)];
    if (walk.returned !== links || unlinked.returned !== 0) throw new BenchError(`the walk gave ${walk.returned} of ${links} links, and ${unlinked.returned} entries have none`);
    return { walk, unlinked };
  });
  const samples = rounds.map(({ walk, unlinked }) => walk.ms + unlinked.ms);
  const [walkMs, unlinkedMs] = [summarise(rounds.map((one) => one.walk.ms)).median, summarise(rounds.map((one) => one.unlinked.ms)).median];
  record({
    metric: "d14-audit-chain", commit: context.commit, unit: "ms", samples,
    clock: { start: "the executor of PostgreSQL starts the statement", stop: "it ended", where: "EXPLAIN (ANALYZE, TIMING OFF), as the role of the hub" },
    counts: { fleet: context.fleet, links, walk_ms: walkMs, unlinked_ms: unlinkedMs, plans: JSON.stringify(rounds.at(-1)) },
    notes: ["the pages are in memory after the seed; the rows are not sent to a client"],
  });
  console.log(`METRIC audit_chain ${summarise(samples).median.toFixed(3)} ms`);
  console.log(`METRIC audit_chain.walk ${walkMs.toFixed(3)} ms`);
  console.log(`METRIC audit_chain.unlinked ${unlinkedMs.toFixed(3)} ms`);
  console.log(`METRIC audit_chain.links ${links} count`);
  return 0;
};
