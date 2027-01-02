import type { ModelSpeed } from '$lib/agent-threads/live/models';
import type { CallResult } from '$lib/agent-threads/live/live.svelte';
import type { Effort, Mode, RunRow } from '$lib/agent-threads/live/run';
import { programName, type Program } from '$lib/agent-threads/thread';
import { PROGRAM_ICONS } from '../../icons/program';
import { CAN, cannot } from '../draft';
import { PERMISSION_MODES, type Catalogue, type Choice, type EffortLevel, type PermissionMode, type Speed } from '../picker/catalogue';

/**
 * What the runner's `set` call changes of a chat after its start (TH110): each part takes effect from the next turn.
 * A part that is left out stays as it is.
 */
export interface SetChange {
  readonly model?: string;
  readonly effort?: Effort;
  readonly mode?: Mode;
  readonly speed?: string;
}

/** The `set` call of the runner without the thread: the page adds it. */
export type SetCall = (change: SetChange) => Promise<CallResult>;

/** The effort of a row, which the runner reads from TH110 on; a row without it shows none. */
export interface EffortOfRow {
  readonly effort?: Effort | null;
}

type Row = RunRow & EffortOfRow;

/**
 * A model a program named when its newest thread started (TH104), as `live/models.ts` reads the runner's `models`
 * call: `id` is what `set` takes. A program that started no thread since the runner did has no list.
 */
export interface ProgramModel {
  readonly id: string;
  readonly label: string;
  readonly efforts: readonly string[];
  readonly defaultEffort?: string | null;
  readonly legacy?: true;
  readonly speeds?: readonly ModelSpeed[];
}

/** The id of each mode of a run in the picker's list of permissions. */
export const MODE_IDS: Readonly<Record<Mode, string>> = { ask: 'approval-required', accept_edits: 'auto-accept-edits', full_access: 'full-access', plan: 'plan' };
/** The word of each effort, as the picker shows it. */
export const EFFORT_WORDS: Readonly<Record<Effort, string>> = { low: 'Low', medium: 'Medium', high: 'High', xhigh: 'Extra High', max: 'Max', ultra: 'Ultra' };
const EFFORTS = Object.keys(EFFORT_WORDS) as Effort[];

const NO_AUTO = 'The runner has no such mode.';
const NO_PLAN = 'Codex has no plan mode.';

/** The runner's own fourth mode, which T3 Code's four do not have (03 A.4.1): the program plans and changes nothing. */
const PLAN_MODE: PermissionMode = { id: 'plan', label: 'Plan', description: 'Plan the work; change no file and run no command.', icon: 'eye', can: CAN };

/** A level as the picker lists it; the one the model starts with carries the "Default" tag. */
export const level = (effort: Effort, preset?: string | null): EffortLevel => ({ id: effort, label: EFFORT_WORDS[effort], ...(effort === preset ? { isDefault: true } : {}) });

/** T3 Code's heading of the levels: both programs call their effort reasoning. */
export const EFFORT_HEAD = 'Reasoning';

/** The modes as the picker lists them. Where they can be changed, one that the runner or the program lacks says so. */
function modesOf(row: Row, changes: boolean): readonly PermissionMode[] {
  if (!changes) return [...PERMISSION_MODES, PLAN_MODE];
  const known = new Set(Object.values(MODE_IDS));
  if (['grok', 'copilot', 'opencode'].includes(row.program)) return PERMISSION_MODES.map((mode) => ({ ...mode, can: cannot(`Start a new ${programName(row.program)} thread to change permissions.`) }));
  const offered = PERMISSION_MODES.map((mode) => (known.has(mode.id) ? mode : { ...mode, can: cannot(NO_AUTO) }));
  return [...offered, row.program === 'codex' ? { ...PLAN_MODE, can: cannot(NO_PLAN) } : PLAN_MODE];
}

/**
 * The efforts of a model. Claude Code takes no change of the effort after the start: only the one it runs with is
 * listed. For Codex they are the ones its model names, or each one when the runner gave no list, but Ultra: the runner
 * takes it only for a model that lists it.
 */
function effortsOf(row: Row, changes: boolean, named?: ProgramModel): readonly EffortLevel[] {
  if (!changes || row.program === 'claude_code') return row.effort === undefined || row.effort === null ? [] : [level(row.effort)];
  if (['grok', 'copilot', 'opencode'].includes(row.program) && named === undefined) return [];
  return named === undefined ? EFFORTS.filter((effort) => effort !== 'ultra').map((effort) => level(effort)) : EFFORTS.filter((effort) => named.efforts.includes(effort)).map((effort) => level(effort, named.defaultEffort));
}

// The runner names the standard Codex tier `default` when leaving a faster tier.
export const STANDARD_SPEED = 'default';

export function modelSpeeds(program: Program, named?: ProgramModel): readonly Speed[] {
  if (program !== 'codex' || named?.speeds === undefined) return [];
  const alternatives = named.speeds.filter(({ id }) => id !== STANDARD_SPEED).map((speed): Speed =>
    speed.id === 'fast' ? { ...speed, bolt: 'fast' } : speed,
  );
  return alternatives.length === 0 ? [] : [{ id: STANDARD_SPEED, label: 'Standard' }, ...alternatives];
}

export function selectedSpeed(speeds: readonly Speed[], selected: string | null | undefined): string | null {
  const current = selected ?? STANDARD_SPEED;
  return speeds.some(({ id }) => id === current) ? current : null;
}

/** A name's words as an id: "Opus 5.5" is "opus-5-5". */
const slug = (words: string): string => words.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');

/**
 * The name of the chat's model for the person: the runner's name for it ("Opus 5.5" for `claude-opus-5-5`, whose list
 * names it `opus`), else an id with a version made readable ("claude-opus-5-5" is "Opus 5.5"); any other id as it is. Pure.
 */
export function modelLabel(id: string, listed: readonly ProgramModel[]): string {
  const same = listed.find((model) => model.id === id) ?? listed.find((model) => model.id !== 'default' && (slug(id) === slug(model.label) || slug(id).endsWith(`-${slug(model.label)}`)));
  if (same !== undefined) return same.label;
  const words = id.replace(/^(claude|gpt|gemini|grok)-/i, '').replace(/-\d{8}$/, '').split('-');
  const name = words.filter((word) => !/^\d+$/.test(word));
  const version = words.filter((word) => /^\d+$/.test(word)).join('.');
  if (name.length === 0 || version === '') return id;
  return [...name.map((word) => word.charAt(0).toUpperCase() + word.slice(1)), version].join(' ');
}

/** The rows of the picker: the program's own models where the runner knows them, with the chat's model among them. */
function modelsOf(row: Row, changes: boolean, listed: readonly ProgramModel[]): Catalogue['models'] {
  const current = row.model ?? 'default';
  const blank = { provider: row.program, favourite: false, can: CAN, speeds: [], toggles: [], effortLabel: EFFORT_HEAD } as const;
  const own = { ...blank, id: current, label: row.model === null || row.model === undefined ? 'Default model' : modelLabel(row.model, listed), efforts: effortsOf(row, changes) };
  if (!changes || listed.length === 0) return [own];
  const rows = listed.map((model) => ({
    ...blank, id: model.id, label: model.label, efforts: effortsOf(row, changes, model),
    legacy: model.legacy ?? false, speeds: modelSpeeds(row.program, model),
  }));
  return rows.some((model) => model.id === current) ? rows : [own, ...rows];
}

/**
 * A driven chat as a catalogue: what the picker shows. `changes` says whether the runner takes a change after the
 * start; `listed` are the models of the chat's program, when the runner knows them: without them the model stays.
 */
export function catalogueOf(row: Row, changes: boolean, listed: readonly ProgramModel[] = []): { catalogue: Catalogue; choice: Choice } {
  if (row.localModel && row.model !== null) {
    const available = changes && row.state === 'idle';
    const notice = { words: 'Switch local models when the thread is idle.', failed: false };
    const model = { provider: 'local', id: row.model, label: row.model, can: CAN, efforts: [], speeds: [], toggles: [], favourite: false };
    return {
      catalogue: { providers: [{ id: 'local', name: 'Local', icon: 'laptop', can: CAN, ...(!available && { notice }) }], models: [model], modes: modesOf(row, changes) },
      choice: { runningLocal: available, localRunner: row.program === 'codex' ? 'codex' : 'claude_code', provider: 'local', model: row.model, effort: null, speed: null, toggles: [], mode: MODE_IDS[row.mode] },
    };
  }
  const models = modelsOf(row, changes, listed);
  const speed = selectedSpeed(models.find(({ id }) => id === (row.model ?? 'default'))?.speeds ?? [], row.speed);
  return {
    catalogue: {
      providers: [{ id: row.program, name: programName(row.program), icon: PROGRAM_ICONS[row.program], can: CAN }],
      models,
      modes: modesOf(row, changes),
    },
    choice: { provider: row.program, model: row.model ?? 'default', effort: row.effort ?? null, speed, toggles: [], mode: MODE_IDS[row.mode] },
  };
}

function changedSpeed(row: Row, chosen: string | null, newModel: boolean): string | undefined {
  if (row.program !== 'codex') return undefined;
  const current = row.speed ?? STANDARD_SPEED;
  const speed = chosen ?? (newModel ? STANDARD_SPEED : current);
  return speed === current ? undefined : speed;
}

/** What a new choice changes of the chat, for the `set` call; null when it changes nothing the runner can set. */
export function changeOf(row: Row, next: Choice): SetChange | null {
  const mode = (Object.keys(MODE_IDS) as Mode[]).find((each) => MODE_IDS[each] === next.mode);
  if (row.localModel) return localChange(row, next, mode);
  const effort = EFFORTS.find((each) => each === next.effort);
  // "default" is the composer's own word for a chat that named no model: it is never sent.
  const model = next.model !== (row.model ?? 'default') && next.model !== 'default' ? next.model : undefined;
  const speed = changedSpeed(row, next.speed, model !== undefined);
  const change: SetChange = {
    ...(speed === undefined ? {} : { speed }),
    ...(model !== undefined ? { model } : {}),
    ...(mode !== undefined && mode !== row.mode ? { mode } : {}),
    ...(effort !== undefined && effort !== (row.effort ?? null) ? { effort } : {}),
  };
  return Object.keys(change).length === 0 ? null : change;
}

// A local switch changes the holder's route. The model ID is literal, including "default".
// Permission changes are separate calls, even before the runner publishes the new row.
function localChange(row: Row, next: Choice, mode: Mode | undefined): SetChange | null {
  if (mode !== undefined && mode !== row.mode) return { mode };
  return row.model !== next.model ? { model: next.model } : null;
}
