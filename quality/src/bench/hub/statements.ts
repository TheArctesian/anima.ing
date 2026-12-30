// What the server ran for the hub: pg_stat_statements of the role `anima_hub` in the run database.
// A request is isolated by the "calls % K" method of R1: reset, send the same request K times, keep the statements whose
// calls are a multiple of K. A background statement does not fire a multiple of K times in the short window.
import { psql, type Server } from "../postgres.ts";

export interface StatementRow {
  calls: number;
  rows: number;
  /** The time that the server took for all the calls. */
  ms: number;
  query: string;
}
export interface PerRequest {
  /** Statements run for one request. */
  statements: number;
  /** Rows that those statements returned or changed, for one request. */
  rows: number;
  /** The time that the server took for those statements, for one request. */
  ms: number;
  /** Different statement texts in the request. */
  shapes: number;
  /** The most called statements, as `calls: text`. */
  top: string[];
}
const SEPARATOR = "\u001f";
const SCOPE = (database: string): string =>
  `userid = (SELECT oid FROM pg_roles WHERE rolname = 'anima_hub') AND dbid = (SELECT oid FROM pg_database WHERE datname = '${database}')`;

/** The statements of one request out of the counters of `requests` equal requests (pure). */
export function perRequest(rows: StatementRow[], requests: number): PerRequest {
  const own = rows.filter((row) => row.calls > 0 && row.calls % requests === 0 && !/pg_stat_statements/i.test(row.query));
  const sum = (pick: (row: StatementRow) => number): number => own.reduce((total, row) => total + pick(row), 0) / requests;
  const top = [...own].sort((a, b) => b.calls - a.calls).slice(0, 8).map((row) => `${row.calls / requests}x ${row.query}`);
  return { statements: sum((row) => row.calls), rows: sum((row) => row.rows), ms: sum((row) => row.ms), shapes: own.length, top };
}
/** One line of `readStatements` (pure). */
export function parseRow(line: string): StatementRow {
  const [calls = "0", rows = "0", ms = "0", ...query] = line.split(SEPARATOR);
  return { calls: Number(calls), rows: Number(rows), ms: Number(ms), query: query.join(SEPARATOR) };
}
export function resetStatements(server: Server, database: string): void {
  psql(server, database, `SELECT pg_stat_statements_reset((SELECT oid FROM pg_roles WHERE rolname = 'anima_hub'),
    (SELECT oid FROM pg_database WHERE datname = '${database}'), 0::bigint);`);
}
export function readStatements(server: Server, database: string): StatementRow[] {
  const text = psql(server, database, `SELECT concat_ws(chr(31), calls, rows, total_exec_time, left(regexp_replace(query, '\\s+', ' ', 'g'), 110))
    FROM pg_stat_statements WHERE ${SCOPE(database)};`);
  return text.split("\n").filter((line) => line !== "").map(parseRow);
}
/** All statements that the hub ran since the last reset, background work included. */
export function totalCalls(server: Server, database: string): number {
  return Number(psql(server, database, `SELECT coalesce(sum(calls), 0) FROM pg_stat_statements WHERE ${SCOPE(database)};`).trim());
}
