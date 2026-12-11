/**
 * The start of a new session on any device, on the hub, or on a computer that the person chooses (THR-289, THR-291,
 * R-770, TH210; K1 `startAgentSession`): the choices come from the folders that the nodes offered
 * (`agentThreadStartTargets`) and, on the hub or any device, from the repositories of the projects of the hub; the input
 * keeps one launch ID for each retry of the same start (K10 Section 6.5 B). Pure: the launch ID comes in as a parameter.
 */
import { ANY_DEVICE, THE_HUB, type NodeFolder } from '../../pickers/places';
import type { AgentSessionStartInput, StartChoices, StartTarget } from '../api';

/** The choice of the hub in the place of a computer. A device ID is a UUID, so it is never this word. */
export const HUB = THE_HUB;
/** The choice "Any device" (THR-291): the hub picks the least busy machine that can take the session. */
export const ANY = ANY_DEVICE;

/** The warning of THR-290 that the person accepts before a session starts on the hub, or on any device, which can be the hub. */
/** The one quiet line over the composer (THR-290, THR-294); {@link HUB_LOAD_COPY} is its whole text. */
export const HUB_LOAD_LINE = 'A session on the hub can make the hub slow.';
export const HUB_LOAD_COPY = 'A session on the hub uses the processor and the memory of the hub, which also runs the database and the hub program. On this hub, a session can make the hub slow.';

export interface StartDraft {
  /** A device ID, {@link HUB} or {@link ANY}. */
  device: string;
  program: StartTarget['program'];
  project: string;
  folder: string;
  prompt: string;
  /** The person accepted {@link HUB_LOAD_COPY}; read only on the hub and on any device. */
  hubLoad: boolean;
}

export type StartRead = { readonly ok: true; readonly input: AgentSessionStartInput } | { readonly ok: false; readonly words: string };

/** The hub makes a worktree of the repository: on the hub, and on any device, which the hub places. */
export function hubPlaced(device: string): boolean {
  return device === HUB || device === ANY;
}

/** The nodes that offered a folder, each one time, by name. */
export function startNodes(targets: readonly StartTarget[], names: ReadonlyMap<string, string>): readonly { readonly id: string; readonly name: string }[] {
  return [...new Set(targets.map((target) => target.device))].map((id) => ({ id, name: names.get(id) ?? id })).sort((a, b) => a.name.localeCompare(b.name));
}

/** The repositories that `device` offered for `program`, each one time; on the hub or any device, each repository of a project of the hub. */
export function startProjects(choices: Pick<StartChoices, 'targets' | 'hubProjects'>, device: string, program: StartTarget['program']): readonly string[] {
  if (hubPlaced(device)) return choices.hubProjects;
  return [...new Set(choices.targets.filter((target) => target.device === device && target.program === program).map((target) => target.project))].sort();
}

/** The folders that `device` offered for `program` and `project`. */
export function startFolders(targets: readonly StartTarget[], device: string, program: StartTarget['program'], project: string): readonly string[] {
  return targets.filter((target) => target.device === device && target.program === program && target.project === project).map((target) => target.folder);
}

/** Each folder that `device` offered for `program`, with its repository, for the folder step of "Runs on". */
export function startOffers(targets: readonly StartTarget[], device: string, program: StartTarget['program']): readonly NodeFolder[] {
  return targets
    .filter((target) => target.device === device && target.program === program)
    .map((target) => ({ path: target.folder, note: target.project }))
    .sort((a, b) => a.note.localeCompare(b.note) || a.path.localeCompare(b.path));
}

/** The repository of the folder that `device` offered for `program`; empty when it offered none there. */
export function offeredProject(targets: readonly StartTarget[], device: string, program: StartTarget['program'], folder: string): string {
  return targets.find((target) => target.device === device && target.program === program && target.folder === folder)?.project ?? '';
}

function missing(draft: StartDraft): string | null {
  if (draft.device === '') return 'Choose a computer or the hub.';
  const placed = hubPlaced(draft.device);
  if (draft.project === '' || (!placed && draft.folder === '')) return placed ? 'Choose a repository of the hub.' : 'Choose a project and a folder that the computer offers.';
  if (draft.prompt.trim() === '') return 'Write the first prompt of the session.';
  if (placed && !draft.hubLoad) return 'Accept that the session uses the processor and the memory of the hub.';
  return null;
}

/**
 * The input of `startAgentSession` for this draft, or what is missing. A new session never continues one (OD-THR149 A).
 * On the hub and on any device the input names no device and no folder (the hub makes a worktree, THR-271) and needs
 * the warning of THR-290; any device sends `anyDevice` (THR-291).
 */
export function startInput(draft: StartDraft, launch: string): StartRead {
  const words = missing(draft);
  if (words !== null) return { ok: false, words };
  const common = { launch, program: draft.program, project: draft.project, prompt: draft.prompt };
  if (draft.device === ANY) return { ok: true, input: { ...common, device: null, anyDevice: true, hubLoad: true } };
  return { ok: true, input: draft.device === HUB ? { ...common, device: null, hubLoad: true } : { ...common, device: draft.device, folder: draft.folder, hubLoad: false } };
}

/** The words after the hub answered a start: where it starts, or why it did not. */
export function startedWords(state: string, cause: string | null, device: string): { readonly done: boolean; readonly words: string } {
  const place = device === ANY ? 'machine that the hub picked' : device === HUB ? 'hub' : 'computer';
  if (state === 'refused' || state === 'failed') return { done: false, words: `The ${place} did not start it: ${cause ?? state}.` };
  return { done: true, words: `The session starts on the ${place}. It shows in Code as a thread of that machine.` };
}
