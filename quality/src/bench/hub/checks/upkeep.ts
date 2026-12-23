// The daily upkeep, which a hub also does at its start: on a fleet it deletes old rows for about a minute, more than the checks cost in it.
import { psql } from "../../postgres.ts";
import { BenchError } from "../runs.ts";
import type { HubSession } from "../session.ts";

const EVERY_MS = 500;
/** So many looks with no delete, one after another, mean that the upkeep is over and not between two of its statements. */
const QUIET_LOOKS = 10;

/** Wait until the hub deletes no more rows; gives the seconds that it took. */
export async function upkeepDone(hub: HubSession, limitMs = 300_000): Promise<number> {
  const started = performance.now();
  let quiet = 0;
  while (quiet < QUIET_LOOKS) {
    if (performance.now() - started > limitMs) throw new BenchError(`the upkeep did not end in ${limitMs} ms`);
    await Bun.sleep(EVERY_MS);
    const deleting = psql(hub.server, hub.database, "SELECT count(*) FROM pg_stat_activity WHERE usename = 'anima_hub' AND state = 'active' AND query ~* '^\\s*DELETE';");
    quiet = deleting.trim() === "0" ? quiet + 1 : 0;
  }
  return (performance.now() - started) / 1000;
}
