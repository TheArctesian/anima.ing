import type { Violation } from "../report.ts";
import type { Document } from "./documents.ts";

/** The one list of checks that only a person can do (PLN-014). */
export const CHECKS = "docs/need-human-testing.md";
/** The section whose tables hold the rows of checks that have their steps in an older document. */
const OLDER = "## Checks that other documents hold";
/** The heading of the table that has one row for each entry that is Open or Failed. */
const OPEN = "## Open";

/** Closed: the operator closed the check with no run, so it is not Passed (PLN-009) and not open. */
export type CheckState = "Open" | "Passed" | "Failed" | "Deferred" | "Closed";

/** An entry `HT-nnn` of the list and the state that it is in. */
export interface HumanCheck {
  id: string;
  title: string;
  state: CheckState;
  /** The state line of the entry itself (`State:`, `Status:` or `Result:`), if it has one. */
  own: CheckState | undefined;
  /** The state in its row of the table "Open", if it has a row. */
  row: CheckState | undefined;
  /** The entry that holds the steps, when this entry only says "Same check as HT-nnn". */
  same: string | undefined;
}

// `### HT-007: title`, `### HT-007. title` and `## HT-243 — title`; a suffix such as `HT-188-code` is part of the id.
const ENTRY = /^#{2,3} (HT-[0-9A-Za-z-]+?)(?::|\.| —| -) (.+)$/;
const HEADING = /^#{1,3} /;
const STATE = /^(?:[-*] )?(?:\*\*)?(?:State|Status|Result)(?:\*\*)?[.:]?(?:\*\*)? +(Open|Passed|Failed|Deferred|Closed)\b/;
const WORD = /^(Open|Passed|Failed|Deferred|Closed)\b/;
const SAME = /^Same check as (HT-[0-9A-Za-z-]+)/;

function cells(row: string): string[] {
  return row.split("|").slice(1, -1).map((cell) => cell.trim());
}

function stateOf(text: string): CheckState | undefined {
  return WORD.exec(text)?.[1] as CheckState | undefined;
}

interface Draft {
  id: string;
  title: string;
  own: CheckState | undefined;
}

interface Parsed {
  entries: Draft[];
  rows: Map<string, CheckState | undefined>;
  older: string[][];
}

/** A row of the table "Open" gives the state of its entry; a row of the older section is an older check. */
function readRow(parsed: Parsed, place: { section: string; heading: string }, line: string): void {
  const row = cells(line);
  const id = row[0] ?? "";
  if (place.heading === OPEN && id.startsWith("HT-")) parsed.rows.set(id, stateOf(row.at(-1) ?? ""));
  if (place.section === OLDER && row.length > 1) parsed.older.push(row);
}

function parse(text: string): Parsed {
  const parsed: Parsed = { entries: [], rows: new Map(), older: [] };
  const place = { section: "", heading: "" };
  let entry: Draft | undefined;
  for (const line of text.split("\n")) {
    const found = ENTRY.exec(line);
    if (found !== null) {
      entry = { id: found[1] ?? "", title: found[2] ?? "", own: undefined };
      parsed.entries.push(entry);
    } else if (HEADING.test(line)) {
      entry = undefined;
      place.heading = line.trim();
      if (line.startsWith("## ")) place.section = place.heading;
    } else if (entry !== undefined) {
      entry.own ??= stateOf(STATE.exec(line)?.[1] ?? "");
    } else if (line.startsWith("|")) {
      readRow(parsed, place, line);
    }
  }
  return parsed;
}

/**
 * Each entry of the list with its state. The state line of the entry wins. An entry with no state
 * line takes the state of its row in the table "Open". An entry with neither is Open: only a
 * written result makes a check Passed (PLN-009, PLN-014). The section that holds an entry does not
 * decide its state, because a merge by union can put a new entry at the end of the file.
 */
export function humanChecks(text: string): { entries: HumanCheck[]; older: string[][] } {
  const { entries, rows, older } = parse(text);
  return {
    entries: entries.map(({ id, title, own }) => {
      const row = rows.get(id);
      return { id, title, own, row, state: own ?? row ?? "Open", same: SAME.exec(title)?.[1] };
    }),
    older,
  };
}

/**
 * The table "Open" has a row only for an entry that is Open or Failed, and an entry with a state
 * line and a row gives one state in both places.
 */
export function checkHumanChecks(documents: Document[]): Violation[] {
  const text = documents.find((document) => document.path === CHECKS)?.text ?? "";
  const { rows } = parse(text);
  const closed = [...rows]
    .filter(([, state]) => state === "Passed" || state === "Deferred" || state === "Closed")
    .map(([id, state]) => ({ path: CHECKS, signal: "human-check-row-not-open", detail: `${id} is ${state ?? ""} and has a row in the table "Open"` }));
  const differs = humanChecks(text)
    .entries.filter(({ own, row }) => own !== undefined && row !== undefined && own !== row)
    .map(({ id, own, row }) => ({
      path: CHECKS,
      signal: "human-check-state-differs",
      detail: `${id} says ${own ?? ""} and its row in the table "Open" says ${row ?? ""}`,
    }));
  return [...closed, ...differs];
}
