/**
 * The start of a new session on a computer that the person chooses (THR-289, R-770; K1 `startAgentSession`): the
 * choices come from the folders that the nodes offered (`agentThreadStartTargets`), and the input keeps one launch ID
 * for each retry of the same start (K10 Section 6.5 B). Pure: the launch ID comes in as a parameter.
 */
import type { AgentSessionStartInput, StartTarget } from '../api';

export interface StartDraft {
  device: string;
  program: StartTarget['program'];
  project: string;
  folder: string;
  prompt: string;
}

export type StartRead = { readonly ok: true; readonly input: AgentSessionStartInput } | { readonly ok: false; readonly words: string };

/** The nodes that offered a folder, each one time, by name. */
export function startNodes(targets: readonly StartTarget[], names: ReadonlyMap<string, string>): readonly { readonly id: string; readonly name: string }[] {
  return [...new Set(targets.map((target) => target.device))].map((id) => ({ id, name: names.get(id) ?? id })).sort((a, b) => a.name.localeCompare(b.name));
}

/** The repositories that `device` offered for `program`, each one time. */
export function startProjects(targets: readonly StartTarget[], device: string, program: StartTarget['program']): readonly string[] {
  return [...new Set(targets.filter((target) => target.device === device && target.program === program).map((target) => target.project))].sort();
}

/** The folders that `device` offered for `program` and `project`. */
export function startFolders(targets: readonly StartTarget[], device: string, program: StartTarget['program'], project: string): readonly string[] {
  return targets.filter((target) => target.device === device && target.program === program && target.project === project).map((target) => target.folder);
}

/** The input of `startAgentSession` for this draft, or what is missing. A new session never continues one (OD-THR149 A). */
export function startInput(draft: StartDraft, launch: string): StartRead {
  if (draft.device === '') return { ok: false, words: 'Choose a computer.' };
  if (draft.project === '' || draft.folder === '') return { ok: false, words: 'Choose a project and a folder that the computer offers.' };
  if (draft.prompt.trim() === '') return { ok: false, words: 'Write the first prompt of the session.' };
  return { ok: true, input: { launch, device: draft.device, program: draft.program, project: draft.project, folder: draft.folder, prompt: draft.prompt, hubLoad: false } };
}
