/**
 * The draft of a bot that an agent gave with the MCP tool `anima_bot_draft` (THR-295, TH233): read from the result of
 * the tool call, and put into the form New bot. The result is data from the program: each field is checked for its
 * type, a field that does not fit is left out, and nothing is made from it; only the person makes the bot.
 */
import type { BotEventKind, BotWeekday } from '$lib/hub/generated/graphql';
import type { ToolCall } from '$lib/agent-threads/thread';
import { ANY_DEVICE } from '../../pickers/places';
import type { AgentThreadLaunchProgram, Bot } from '../api';
import { scheduleFieldsOf, type BotDraft } from '../form/form';
import { EVENT_CHIPS, WEEKDAYS } from '../words';

/** What the form still asks for, as the tool names it. */
export type DraftGap = 'name' | 'instructions' | 'repository' | 'trigger';

export interface BotSeed {
  readonly name?: string;
  readonly program?: AgentThreadLaunchProgram;
  readonly projectId?: string;
  readonly repositoryId?: string;
  readonly instructions?: string;
  readonly place?: { readonly deviceId: string; readonly folder: string };
  readonly anyDevice?: boolean;
  readonly schedule?: NonNullable<Bot['schedule']>;
  readonly events?: readonly BotEventKind[];
  readonly workers?: number;
  readonly missing: readonly DraftGap[];
}

const GAPS: readonly DraftGap[] = ['name', 'instructions', 'repository', 'trigger'];
const PROGRAMS: readonly AgentThreadLaunchProgram[] = ['claude_code', 'codex'];
const EVENTS = Object.keys(EVENT_CHIPS) as BotEventKind[];

/** What the draft is read from: a call of a tool with its result. */
export type DraftCall = Pick<ToolCall, 'name' | 'input' | 'output' | 'failed'>;

/** Claude Code names the call `mcp__<server>__anima_bot_draft`; Codex names it `mcp`, with `<server> anima_bot_draft`. */
export function isDraftCall(name: string, input: string): boolean {
  return /(^|__)anima_bot_draft$/.test(name) || (name === 'mcp' && /(^|\s)anima_bot_draft$/.test(input.trim()));
}

type Fields = Readonly<Record<string, unknown>>;

function fields(value: unknown): Fields | null {
  return typeof value === 'object' && value !== null && !Array.isArray(value) ? (value as Fields) : null;
}

function text(value: unknown): string | undefined {
  return typeof value === 'string' ? value : undefined;
}

function oneOf<T extends string>(value: unknown, allowed: readonly T[]): T | undefined {
  return allowed.find((each) => each === value);
}

function listOf<T extends string>(value: unknown, allowed: readonly T[]): T[] | undefined {
  if (!Array.isArray(value)) return undefined;
  const kept = value.map((each) => oneOf(each, allowed));
  return kept.every((each) => each !== undefined) ? kept : undefined;
}

function count(value: unknown): number | undefined {
  return typeof value === 'number' && Number.isInteger(value) ? value : undefined;
}

function placeOf(value: unknown): BotSeed['place'] {
  const place = fields(value);
  const deviceId = text(place?.['deviceId']);
  const folder = text(place?.['folder']);
  return deviceId === undefined || folder === undefined ? undefined : { deviceId, folder };
}

function scheduleOf(value: unknown): BotSeed['schedule'] {
  const schedule = fields(value);
  const timeZone = text(schedule?.['timeZone']);
  if (schedule === null || timeZone === undefined) return undefined;
  const everyHours = count(schedule['everyHours']) ?? null;
  const time = text(schedule['time']) ?? null;
  if ((everyHours === null) === (time === null)) return undefined;
  return { time, days: listOf<BotWeekday>(schedule['days'], WEEKDAYS) ?? [], everyHours, timeZone };
}

/** Keeps only the fields that are given and fit; `undefined` ones are dropped, so the form keeps its own. */
function given<T extends object>(value: T): T {
  return Object.fromEntries(Object.entries(value).filter((entry) => entry[1] !== undefined)) as T;
}

/** The draft of one tool call, or `null` when the call is not `anima_bot_draft`, failed or gave no readable result. */
export function draftOf(tool: DraftCall): BotSeed | null {
  if (!isDraftCall(tool.name, tool.input) || tool.failed || tool.output === null) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(tool.output);
  } catch {
    return null;
  }
  const answer = fields(parsed);
  const draft = fields(answer?.['draft']);
  const missing = listOf(answer?.['missing'], GAPS);
  if (draft === null || missing === undefined) return null;
  const projectId = text(draft['projectId']);
  const repositoryId = text(draft['repositoryId']);
  const pair = projectId !== undefined && repositoryId !== undefined;
  return given({
    name: text(draft['name']),
    program: oneOf(draft['program'], PROGRAMS),
    projectId: pair ? projectId : undefined,
    repositoryId: pair ? repositoryId : undefined,
    instructions: text(draft['instructions']),
    place: placeOf(draft['place']),
    anyDevice: typeof draft['anyDevice'] === 'boolean' ? draft['anyDevice'] : undefined,
    schedule: scheduleOf(draft['schedule']),
    events: listOf(draft['events'], EVENTS),
    workers: count(draft['workers']),
    missing,
  });
}

/** The draft of the last `anima_bot_draft` call among `tools` that gave one: the agent's newest version of it. */
export function lastDraft(tools: readonly DraftCall[]): BotSeed | null {
  for (const tool of [...tools].reverse()) {
    const seed = draftOf(tool);
    if (seed !== null) return seed;
  }
  return null;
}

/** The form with the draft in it: each field that the draft gives; the form keeps its own for the rest. */
export function seeded(draft: BotDraft, seed: BotSeed, zone: string): BotDraft {
  const place = seed.anyDevice === true ? ANY_DEVICE : seed.place?.deviceId;
  return {
    ...draft,
    name: seed.name ?? draft.name,
    program: seed.program ?? draft.program,
    projectId: seed.projectId ?? draft.projectId,
    repositoryId: seed.repositoryId ?? draft.repositoryId,
    place: place ?? draft.place,
    folder: seed.anyDevice === true ? '' : (seed.place?.folder ?? draft.folder),
    instructions: seed.instructions ?? draft.instructions,
    ...(seed.schedule === undefined ? {} : scheduleFieldsOf(seed.schedule, zone)),
    events: seed.events === undefined ? draft.events : [...seed.events],
    workers: seed.workers ?? draft.workers,
  };
}
