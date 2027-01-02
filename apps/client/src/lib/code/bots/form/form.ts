/**
 * The form of a bot (THR-261 to THR-266, THR-272, THR-291, THR-293): what the person fills in, its checks, and the K1
 * `BotInput` that `makeBot` and `changeBot` take. Pure: the time zone comes in as a parameter.
 */
import type { BotEventKind, BotWeekday } from '$lib/hub/generated/graphql';
import { validModel } from '../../nodes/workspace/preference/model';
import { accountField, type AgentAccount, CHOOSE_ACCOUNT, type Wanted } from '../../accounts/choice';
import { ANY_DEVICE, placeEntries, THE_HUB, type NodeFolder, type PlaceEntry } from '../../pickers/places';
import type { AgentThreadLaunchProgram, Bot, BotChoices, BotImportDraft, BotInput } from '../api';
import { WEEKDAYS } from '../words';

export type ScheduleMode = 'none' | 'time' | 'every';

export interface BotDraft {
  name: string;
  program: AgentThreadLaunchProgram;
  localModel: string;
  projectId: string;
  repositoryId: string;
  /** `hub`, `any` (any device, THR-291) or the device ID of a node. */
  place: string;
  folder: string;
  /** The account of the hub; `null` is the default of the program (THR-342). Not read on a computer, which has its own sign-in. */
  account: Wanted;
  instructions: string;
  mode: ScheduleMode;
  time: string;
  days: BotWeekday[];
  everyHours: number;
  timeZone: string;
  events: BotEventKind[];
  workers: number;
}

export type DraftField = 'name' | 'project' | 'repository' | 'place' | 'account' | 'localModel' | 'instructions' | 'schedule' | 'workers';
export type DraftRead = { readonly ok: true; readonly input: BotInput } | { readonly ok: false; readonly errors: Partial<Record<DraftField, string>> };

const NAME = /^[a-z][a-z0-9-]{0,31}$/;
const TIME = /^([01][0-9]|2[0-3]):[0-5][0-9]$/;
const MOST_INSTRUCTIONS = 20_000;
/** A control character other than a line end and a tab (K1 `Bot.instructions`). */
// eslint-disable-next-line no-control-regex -- the rule of K1 names these characters
const CONTROL = /[\u0000-\u0008\u000B-\u001F\u007F]/;

/** A new bot runs on the hub (THR-264) when it is mentioned; a schedule is one toggle away. */
export function emptyDraft(zone: string): BotDraft {
  return { name: '', localModel: '', program: 'claude_code', projectId: '', repositoryId: '', place: THE_HUB, folder: '', account: null, instructions: '', mode: 'none', time: '09:00', days: [...WEEKDAYS.slice(0, 5)], everyHours: 6, timeZone: zone, events: ['MENTION'], workers: 2 };
}

type ScheduleFields = Pick<BotDraft, 'mode' | 'time' | 'days' | 'everyHours' | 'timeZone'>;

/** The fields of a schedule as the hub sent it (a bot, or a draft of an import); none: the defaults, switched off. */
export function scheduleFieldsOf(schedule: Bot['schedule'], zone: string): ScheduleFields {
  const mode: ScheduleMode = schedule === null ? 'none' : schedule.everyHours === null ? 'time' : 'every';
  return {
    mode, time: schedule?.time ?? '09:00', days: schedule === null || schedule.days.length === 0 ? [...WEEKDAYS.slice(0, 5)] : [...schedule.days],
    everyHours: schedule?.everyHours ?? 6, timeZone: schedule?.timeZone ?? zone,
  };
}

/** The place of a bot as the form holds it: `any`, `hub` or the device ID of its node. */
export function placeOf(place: Bot['place']): string {
  if (place.anyDevice) return ANY_DEVICE;
  return place.deviceId ?? THE_HUB;
}

export function draftOf(bot: Bot, zone: string): BotDraft {
  return {
    name: bot.name, localModel: bot.localModel ?? '', program: bot.program, projectId: bot.projectId, repositoryId: bot.repositoryId,
    place: placeOf(bot.place), folder: bot.place.folder ?? '', account: bot.hubAccount ?? null, instructions: bot.instructions,
    ...scheduleFieldsOf(bot.schedule, zone), events: [...bot.events], workers: bot.workers,
  };
}

/**
 * The form with a draft of an import or of a template file in it (THR-292): its program, instructions, schedule and
 * events, and its name when the form has none. The repository, the place and the workers stay as the person chose.
 */
export function withImported(draft: BotDraft, imported: BotImportDraft, zone: string): BotDraft {
  return {
    ...draft, name: draft.name === '' ? imported.name : draft.name, program: imported.program, account: imported.program === draft.program ? draft.account : null, instructions: imported.instructions,
    ...scheduleFieldsOf(imported.schedule, zone), events: [...imported.events],
  };
}

function scheduleError(draft: BotDraft): string | undefined {
  if (draft.mode === 'none') return draft.events.length === 0 ? 'Give a schedule or an event of GitHub: a bot needs a trigger.' : undefined;
  if (draft.timeZone.trim() === '') return 'Give a time zone.';
  if (draft.mode === 'every') return Number.isInteger(draft.everyHours) && draft.everyHours >= 1 && draft.everyHours <= 168 ? undefined : 'Every 1 to 168 hours.';
  if (!TIME.test(draft.time)) return 'Write the time as HH:MM, for example 09:00.';
  return draft.days.length === 0 ? 'Choose one day or more.' : undefined;
}

function instructionsError(text: string): string | undefined {
  if (text.trim() === '') return 'Write what the bot does at each run.';
  if (text.length > MOST_INSTRUCTIONS) return `At most ${MOST_INSTRUCTIONS.toLocaleString('en-US')} characters.`;
  return CONTROL.test(text) ? 'Remove the control characters: only line ends and tabs may stay.' : undefined;
}

export function pinned(place: string): boolean {
  return place !== THE_HUB && place !== ANY_DEVICE;
}

function modelError(draft: BotDraft): string | undefined {
  if (!draft.localModel) return undefined;
  if (!pinned(draft.place)) return 'Choose a specific node or clear the local model.';
  return draft.localModel.startsWith('@') && validModel(draft.localModel) ? undefined : 'Choose a local model on this node.';
}

function errorsOf(draft: BotDraft, held: readonly AgentAccount[]): Partial<Record<DraftField, string>> {
  const errors: Partial<Record<DraftField, string | undefined>> = {
    name: NAME.test(draft.name) ? undefined : '1 to 32 lower-case letters, digits and hyphens, with a letter first.',
    project: draft.projectId === '' ? 'Choose a repository.' : undefined,
    repository: draft.repositoryId === '' ? 'Choose a repository.' : undefined,
    localModel: modelError(draft),
    place: pinned(draft.place) && draft.folder === '' ? 'Choose a folder that the node offers for this program and repository.' : undefined,
    account: !pinned(draft.place) && accountField(held, draft.account) === null ? CHOOSE_ACCOUNT : undefined,
    instructions: instructionsError(draft.instructions),
    schedule: scheduleError(draft),
    workers: Number.isInteger(draft.workers) && draft.workers >= 0 ? undefined : 'Give 0 or more workers.',
  };
  return Object.fromEntries(Object.entries(errors).filter((entry): entry is [DraftField, string] => entry[1] !== undefined));
}

/** The input of `makeBot` and `changeBot`, or the words of each field that is wrong. `held`: the accounts of its program on the hub. */
export function inputOf(draft: BotDraft, held: readonly AgentAccount[] = []): DraftRead {
  const errors = errorsOf(draft, held);
  if (Object.keys(errors).length > 0) return { ok: false, errors };
  const zone = draft.timeZone.trim();
  const schedule = draft.mode === 'none' ? null : draft.mode === 'every' ? { everyHours: draft.everyHours, timeZone: zone } : { time: draft.time, days: WEEKDAYS.filter((day) => draft.days.includes(day)), timeZone: zone };
  return {
    ok: true,
    input: {
      name: draft.name, program: draft.program, projectId: draft.projectId, repositoryId: draft.repositoryId,
      place: draft.place === THE_HUB || draft.place === ANY_DEVICE ? null : { deviceId: draft.place, folder: draft.folder },
      ...(draft.localModel && { localModel: draft.localModel }),
      anyDevice: draft.place === ANY_DEVICE,
      ...(!pinned(draft.place) && accountField(held, draft.account)),
      instructions: draft.instructions, schedule, events: [...draft.events], workers: draft.workers,
    },
  };
}

type Target = BotChoices['agentThreadStartTargets'][number];

/** A start target names a repository as host/owner/name; a repository of a project is owner/name. */
function sameRepository(target: Target, fullName: string): boolean {
  return target.project === fullName || target.project.endsWith(`/${fullName}`);
}

/** The nodes that offered a folder for this program and repository (TH33), each one time. */
export function nodesFor(targets: readonly Target[], program: AgentThreadLaunchProgram, fullName: string | undefined): readonly string[] {
  if (fullName === undefined) return [];
  return [...new Set(targets.filter((target) => target.program === program && sameRepository(target, fullName)).map((target) => target.device))];
}

/** The folders that `device` offered for this program and repository (K1 `BotPlaceInput`). */
export function foldersFor(targets: readonly Target[], device: string, program: AgentThreadLaunchProgram, fullName: string | undefined): readonly string[] {
  if (fullName === undefined) return [];
  return [...new Set(targets.filter((target) => target.device === device && target.program === program && sameRepository(target, fullName)).map((target) => target.folder))];
}

/** The rows of "Runs on" for a bot, and the folders of each node (THR-264, THR-291). */
export interface FormPlaces {
  readonly entries: readonly PlaceEntry[];
  readonly folders: (device: string) => readonly NodeFolder[];
}

/** A node can be chosen when it offered a folder of the chosen repository for the program; before a repository is chosen, each node that is up. */
export function formPlaces(choices: BotChoices | null, hubReady: boolean | null, program: AgentThreadLaunchProgram, fullName: string | undefined): FormPlaces {
  const devices = choices?.devices.edges.map(({ node }) => node) ?? [];
  const targets = choices?.agentThreadStartTargets ?? [];
  const offered = fullName === undefined ? null : new Set(nodesFor(targets, program, fullName));
  return {
    entries: placeEntries(devices, { hubReady, offered }).filter((entry) => entry.id !== ANY_DEVICE || choices?.supportsAnyDevice !== false),
    folders: (device) => foldersFor(targets, device, program, fullName).map((path) => ({ path })),
  };
}
