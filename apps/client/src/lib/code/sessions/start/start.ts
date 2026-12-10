/**
 * The start of a new session on a computer that the person chooses, or on the hub (THR-289, R-770, TH210; K1
 * `startAgentSession`): the choices come from the folders that the nodes offered (`agentThreadStartTargets`) and, on
 * the hub, from the repositories of the projects of the hub; the input keeps one launch ID for each retry of the same
 * start (K10 Section 6.5 B). Pure: the launch ID comes in as a parameter.
 */
import type { AgentSessionStartInput, StartChoices, StartTarget } from '../api';

/** The choice of the hub in the place of a computer. A device ID is a UUID, so it is never this word. */
export const HUB = 'hub';

/** The warning of THR-290 that the person accepts before a session starts on the hub. */
export const HUB_LOAD_COPY = 'A session on the hub uses the processor and the memory of the hub, which also runs the database and the hub program. On this hub, a session can make the hub slow.';

export interface StartDraft {
  /** A device ID, or {@link HUB}. */
  device: string;
  program: StartTarget['program'];
  project: string;
  folder: string;
  prompt: string;
  /** The person accepted {@link HUB_LOAD_COPY}; read only on the hub. */
  hubLoad: boolean;
}

export type StartRead = { readonly ok: true; readonly input: AgentSessionStartInput } | { readonly ok: false; readonly words: string };

/** The nodes that offered a folder, each one time, by name. */
export function startNodes(targets: readonly StartTarget[], names: ReadonlyMap<string, string>): readonly { readonly id: string; readonly name: string }[] {
  return [...new Set(targets.map((target) => target.device))].map((id) => ({ id, name: names.get(id) ?? id })).sort((a, b) => a.name.localeCompare(b.name));
}

/** The repositories that `device` offered for `program`, each one time; on the hub, each repository of a project of the hub. */
export function startProjects(choices: StartChoices, device: string, program: StartTarget['program']): readonly string[] {
  if (device === HUB) return choices.hubProjects;
  return [...new Set(choices.targets.filter((target) => target.device === device && target.program === program).map((target) => target.project))].sort();
}

/** The folders that `device` offered for `program` and `project`. */
export function startFolders(targets: readonly StartTarget[], device: string, program: StartTarget['program'], project: string): readonly string[] {
  return targets.filter((target) => target.device === device && target.program === program && target.project === project).map((target) => target.folder);
}

/**
 * The input of `startAgentSession` for this draft, or what is missing. A new session never continues one (OD-THR149 A).
 * On the hub the input names no device and no folder (the hub makes a worktree, THR-271) and needs the warning of THR-290.
 */
export function startInput(draft: StartDraft, launch: string): StartRead {
  if (draft.device === '') return { ok: false, words: 'Choose a computer or the hub.' };
  const hub = draft.device === HUB;
  if (draft.project === '' || (!hub && draft.folder === '')) return { ok: false, words: hub ? 'Choose a project of the hub.' : 'Choose a project and a folder that the computer offers.' };
  if (draft.prompt.trim() === '') return { ok: false, words: 'Write the first prompt of the session.' };
  if (hub && !draft.hubLoad) return { ok: false, words: 'Accept that the session uses the processor and the memory of the hub.' };
  const common = { launch, program: draft.program, project: draft.project, prompt: draft.prompt };
  return { ok: true, input: hub ? { ...common, device: null, hubLoad: true } : { ...common, device: draft.device, folder: draft.folder, hubLoad: false } };
}
