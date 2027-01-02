/**
 * The review of an import (THR-292): which drafts become bots, with which names and programs, where they go, and what
 * comes across and what stays behind. Pure: the drafts, the names of the bots of the hub and the time zone come in.
 */
import type { AgentThreadLaunchProgram, BotImportDraft, BotInput } from '../api';
import { emptyDraft, inputOf, withImported, type DraftField } from '../form/form';
import { EVENT_CHIPS, scheduleWords } from '../words';
import { programName } from '$lib/agent-threads/thread';

export interface ReviewRow {
  /** The path of the file that gave the draft: the key of the row. */
  readonly origin: string;
  readonly draft: BotImportDraft;
  chosen: boolean;
  name: string;
  program: AgentThreadLaunchProgram;
}

/** Where each chosen bot goes: one repository and one place for all of them. */
export interface ImportPlace {
  readonly projectId: string;
  readonly repositoryId: string;
  /** `hub`, `any` or the device ID of a node. */
  readonly place: string;
  readonly folder: string;
}

export function reviewRows(drafts: readonly BotImportDraft[]): ReviewRow[] {
  return drafts.map((draft) => ({ origin: draft.origin, draft, chosen: true, name: draft.name, program: draft.program }));
}

/** Why the name of `row` cannot be made: a bot of the hub has it, or another chosen row does. */
export function nameClash(row: ReviewRow, rows: readonly ReviewRow[], existing: ReadonlySet<string>): string | null {
  if (existing.has(row.name)) return 'A bot of the hub has this name.';
  return rows.some((other) => other !== row && other.chosen && other.name === row.name) ? 'Another bot of this import has this name.' : null;
}

/** What comes across, in words: the name, what it does, the program, the schedule and each event. */
export function comesAcross(row: ReviewRow): readonly string[] {
  const { draft } = row;
  return [
    'Name',
    'What it does',
    programName(row.program),
    ...(draft.schedule === null ? [] : [scheduleWords(draft.schedule)]),
    ...draft.events.map((kind) => EVENT_CHIPS[kind]),
  ];
}

const FIELD_WORDS: Readonly<Record<DraftField, string>> = {
  name: 'name', project: 'repository', repository: 'repository', place: 'place', account: 'account', localModel: 'local model', instructions: 'what it does', schedule: 'trigger', workers: 'workers',
};

export type ImportRead =
  | { readonly ok: true; readonly inputs: readonly { readonly origin: string; readonly input: BotInput }[] }
  | { readonly ok: false; readonly problems: ReadonlyMap<string, string> };

/**
 * The input of `makeBot` for each chosen row, or the words of each row that cannot be made. A clash of names, a
 * missing repository or place, and a draft with no trigger are said before any bot is made.
 */
export function importInputs(rows: readonly ReviewRow[], where: ImportPlace, existing: ReadonlySet<string>, zone: string): ImportRead {
  const problems = new Map<string, string>();
  const inputs: { origin: string; input: BotInput }[] = [];
  for (const row of rows.filter((each) => each.chosen)) {
    const clash = nameClash(row, rows, existing);
    const draft = { ...withImported(emptyDraft(zone), row.draft, zone), name: row.name, program: row.program, ...where };
    const read = inputOf(draft);
    if (clash !== null) problems.set(row.origin, clash);
    else if (!read.ok) problems.set(row.origin, Object.entries(read.errors).map(([field, words]) => `${FIELD_WORDS[field as DraftField]}: ${words}`).join(' '));
    else inputs.push({ origin: row.origin, input: read.input });
  }
  return problems.size > 0 ? { ok: false, problems } : { ok: true, inputs };
}
