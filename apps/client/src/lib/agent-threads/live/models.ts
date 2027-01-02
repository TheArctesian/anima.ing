import type { Program } from '../thread';

export interface ModelSpeed {
  readonly id: string;
  readonly label: string;
  readonly description?: string;
}

/** A model the program named at the start of its newest thread (TH104); `id` is what a start or a `set` names. */
export interface ProgramModel {
  readonly id: string;
  readonly label: string;
  readonly efforts: readonly string[];
  readonly defaultEffort: string | null;
  readonly legacy?: true;
  readonly speeds?: readonly ModelSpeed[];
}

export type ModelLists = Partial<Readonly<Record<Program, readonly ProgramModel[]>>>;

type ModelListState = 'listed' | 'asking' | 'failed' | 'missing' | 'not_asked';

interface ProgramModelStatus {
  readonly state: ModelListState;
  readonly since?: number;
  readonly reason?: string;
  /** The program said that nobody is signed in to it on this computer. */
  readonly signedOut?: true;
}

export type ModelStatuses = Partial<Readonly<Record<Program, ProgramModelStatus>>>;

const PROGRAMS: readonly string[] = ['claude_code', 'codex', 'grok', 'copilot', 'opencode'];
const LIST_STATES: readonly string[] = ['listed', 'asking', 'failed', 'missing', 'not_asked'];

function speedsFrom(value: unknown): readonly ModelSpeed[] {
  if (!Array.isArray(value)) return [];
  const speeds = new Map<string, ModelSpeed>();
  for (const tier of (value as unknown[]).slice(0, 32)) {
    if (typeof tier !== 'object' || tier === null) continue;
    const { id, name, description } = tier as Record<string, unknown>;
    if (typeof id !== 'string' || !/^[a-z\d_.-]{1,64}$/i.test(id) || typeof name !== 'string' || name.trim() === '') continue;
    speeds.set(id, { id, label: name, ...(typeof description === 'string' ? { description } : {}) });
  }
  return [...speeds.values()];
}

function modelFrom(value: unknown): ProgramModel | null {
  if (typeof value !== 'object' || value === null) return null;
  const { value: id, name, efforts, default_effort: defaultEffort, legacy, speeds } = value as Record<string, unknown>;
  if (typeof id !== 'string' || typeof name !== 'string') return null;
  const named = Array.isArray(efforts) ? efforts.filter((each): each is string => typeof each === 'string') : [];
  const tiers = speedsFrom(speeds);
  return {
    id,
    label: name,
    efforts: named,
    defaultEffort: typeof defaultEffort === 'string' ? defaultEffort : null,
    ...(legacy === true ? { legacy: true } : {}),
    ...(tiers.length === 0 ? {} : { speeds: tiers }),
  };
}

export function modelListsFrom(value: unknown): ModelLists | null {
  if (!Array.isArray(value)) return null;
  const lists: Partial<Record<Program, ProgramModel[]>> = {};
  for (const row of value as unknown[]) {
    if (typeof row !== 'object' || row === null) continue;
    const { program, models } = row as Record<string, unknown>;
    if (typeof program !== 'string' || !PROGRAMS.includes(program) || !Array.isArray(models)) continue;
    lists[program as Program] = models.map(modelFrom).filter((model): model is ProgramModel => model !== null);
  }
  return lists;
}

export function modelStatusesFrom(value: unknown): ModelStatuses | undefined {
  if (!Array.isArray(value)) return undefined;
  const statuses: Partial<Record<Program, ProgramModelStatus>> = {};
  for (const row of value as unknown[]) {
    if (typeof row !== 'object' || row === null) continue;
    const { program, state, since, reason, signed_out: signedOut } = row as Record<string, unknown>;
    if (typeof program !== 'string' || !PROGRAMS.includes(program)) continue;
    if (typeof state !== 'string' || !LIST_STATES.includes(state)) continue;
    const time = typeof since === 'string' ? Date.parse(since) : NaN;
    statuses[program as Program] = {
      state: state as ModelListState,
      ...(Number.isFinite(time) ? { since: time } : {}),
      ...(typeof reason === 'string' && reason.trim() !== '' ? { reason } : {}),
      ...(signedOut === true ? { signedOut: true } : {}),
    };
  }
  return statuses;
}
