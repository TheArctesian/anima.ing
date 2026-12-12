/** Frames of the thread runner's local socket (TH14, THR-128); each crosses a process boundary, so each field is checked. */

import { attachedFrom, promptFilesFrom, type AttachAction, type Attached, type PromptFiles } from './attachments';
import { projectsFrom, type ProjectAction, type ProjectsOutcome } from '../projects/projects';
import { isRunnerId, lineageFrom, usageFrom, workspaceFrom, type RunLineage, type RunUsage, type RunWorkspace } from './details';
import { folderOutcomeFrom, workspaceFileFrom, type FolderOutcome, type WorkspaceFileAction, type WorkspaceFileOutcome } from './files';
import { modelListsFrom, modelStatusesFrom, type ModelLists, type ModelStatuses } from './models';
import { listingsFrom, type Listing, type ListingChange } from '../listing/listing';
import type { Program } from '../thread';
import type { Answer } from '../requests/answer';
import { workspaceChangesFrom, type VersionAction, type VersionOutcome, type WorkspaceChangesAction, type WorkspaceChangesOutcome, type WorkspaceViewedAction } from '../workspace/changes';
import type { WorkspaceReviewAction } from '../workspace/comments';
import { gitFrom, type GitAction, type GitOutcome } from '../workspace/git-wire';
import { terminalFrom, type TerminalAction, type TerminalOutcome } from '../workspace/terminal';
import { refusedFrom, type RefusedOutcome } from './refusals';
import { commandsFrom, type ChosenSkill, type CommandsOutcome } from './wire/commands';
import { earlierFrom, type EarlierAction, type EarlierPage } from './wire/earlier';
import { saidFrom } from './wire/said';
import { executionFrom, type ExecutionAction, type ExecutionOutcome } from './wire/execution';
import { profilesFrom, type ProfilesAction, type ProfilesOutcome } from './wire/profiles';
import type { StartAction } from './wire/start';

import { lastTurnFrom, queuedFrom, type LastTurn, type QueuedPrompt } from './queue';

export type { Answer } from '../requests/answer';

export type RunState = 'starting' | 'working' | 'needs_you' | 'idle' | 'stopped' | 'unknown';
export type Mode = 'full_access' | 'accept_edits' | 'ask' | 'plan';
export type Effort = 'low' | 'medium' | 'high' | 'xhigh' | 'max' | 'ultra';
export type RequestKind = 'command' | 'file_change' | 'tool' | 'question';

export interface RunRow {
  readonly previewFiles?: true;
  readonly id: string;
  readonly lineage?: RunLineage | null;
  /** The thread whose agent started this one with the tools of its tree (THR-066). */
  readonly parent?: string;
  /** Why the tree of this root thread waits for the person (THR-110). */
  readonly treeHeld?: string;
  readonly sideChatCapable?: boolean;
  readonly program: Program;
  readonly localTerminalCapable?: boolean;
  readonly folder: string;
  readonly mode: Mode;
  readonly model: string | null;
  readonly state: RunState;
  /** The program's own ID of the session or thread, when it named one. */
  readonly session: string | null;
  readonly title: string;
  readonly started: Date;
  /** Why the program ended, when it did. */
  readonly ended: string | null;
  /** The runner's IDs of the requests that wait for an answer. */
  readonly open: readonly string[];
  /** The prompts that wait for the turn to end, oldest first (TH109). */
  readonly queued?: readonly QueuedPrompt[];
  readonly queuePaused?: true;
  readonly lastTurn?: LastTurn | null;
  readonly effort?: Effort | null;
  readonly speed?: string | null;
  /** Where the thread works, and the use of tokens that the program last said (TH112). */
  readonly workspace?: RunWorkspace | null;
  readonly usage?: RunUsage | null;
}

export interface Question {
  readonly key: string;
  readonly header: string | null;
  readonly text: string;
  readonly choices: readonly string[];
  readonly many: boolean;
}

/** What a program asks the person, as the program named it (THR-032). */
export interface Ask {
  readonly kind: RequestKind;
  readonly tool: string;
  readonly subject: string;
  readonly diff: string | null;
  readonly sessionRules: readonly string[];
  readonly questions: readonly Question[];
}

/** Something the program said. Only the kinds that the page draws are kept. */
export type Said =
  | { readonly kind: 'text_delta'; readonly text: string }
  | { readonly kind: 'message'; readonly text: string }
  | { readonly kind: 'tool_call'; readonly id: string; readonly name: string; readonly input: string }
  | { readonly kind: 'tool_output_delta'; readonly id: string; readonly text: string }
  | { readonly kind: 'tool_output'; readonly id: string; readonly output: string; readonly failed: boolean; readonly changedPaths?: readonly string[] }
  | { readonly kind: 'turn_ended'; readonly outcome: string; readonly detail: string | null; readonly sourceTurn?: string }
  | { readonly kind: 'notice'; readonly text: string };

export type Change =
  | { readonly change: 'said'; readonly event: Said }
  | { readonly change: 'asked'; readonly request: string; readonly ask: Ask }
  | { readonly change: 'closed'; readonly request: string; readonly why: string }
  /** `images` and `files`: what went with the prompt (TH111). */
  | ({ readonly change: 'prompt'; readonly text: string; readonly source: string } & PromptFiles)
  | { readonly change: 'state'; readonly state: RunState; readonly row: RunRow };

export interface Update {
  readonly thread: string;
  readonly seq: number;
  readonly change: Change;
}

export interface Limits {
  readonly depth: number;
  readonly children: number;
  readonly running: number;
}

export type Outcome =
  | WorkspaceFileOutcome
  | TerminalOutcome
  | WorkspaceChangesOutcome
  | GitOutcome
  | VersionOutcome
  | ProjectsOutcome
  | EarlierPage
  | ExecutionOutcome
  | CommandsOutcome
  | ProfilesOutcome
  | { readonly outcome: 'ok' }
  | { readonly outcome: 'started'; readonly thread: string }
  /** `holder`: words while the holder of the programs is older than the daemon (TH98). */
  | { readonly outcome: 'threads'; readonly threads: readonly RunRow[]; readonly holder?: string }
  | { readonly outcome: 'limits'; readonly limits: Limits }
  | { readonly outcome: 'stopped'; readonly allEnded: boolean }
  | { readonly outcome: 'listings'; readonly listings: readonly Listing[] }
  /** A folder's notice (THR-046), the files of a thread's folder (TH108), or the folders in a folder (TH113). */
  | FolderOutcome
  /** The models that each program named at the start of its newest thread (TH104). */
  | { readonly outcome: 'models'; readonly models: ModelLists; readonly statuses?: ModelStatuses }
  | Attached
  /**
   * `said`: the words of the runner for a refusal that names a program and its path; `answered`: the other copies of a
   * program that did not answer, which did (TH97).
   */
  | RefusedOutcome;

export type Action =
  | WorkspaceFileAction
  | TerminalAction
  | ProjectAction
  | EarlierAction
  | ExecutionAction
  | WorkspaceChangesAction
  | GitAction
  | WorkspaceViewedAction
  | WorkspaceReviewAction
  | VersionAction
  | ProfilesAction
  | { readonly call: 'list' }
  | { readonly call: 'side_chat'; readonly parent: string; readonly source_turn: string }
  | StartAction
  /** `attachments`: the IDs of files that the person attached for this prompt (TH111). */
  | { readonly call: 'send'; readonly thread: string; readonly text: string; readonly attachments?: readonly string[]; readonly skills?: readonly ChosenSkill[] }
  | AttachAction
  | { readonly call: 'answer'; readonly thread: string; readonly request: string; readonly answer: Answer }
  | { readonly call: 'interrupt'; readonly thread: string }
  | { readonly call: 'stop'; readonly thread: string }
  | { readonly call: 'raise_limit' }
  | { readonly call: 'folder'; readonly folder: string }
  /** The folders in an absolute folder, to choose a project by browsing (TH113); hidden ones only with `hidden`. */
  | { readonly call: 'folders'; readonly folder: string; readonly hidden?: boolean }
  | { readonly call: 'listings' }
  | { readonly call: 'change_listing'; readonly thread: string; readonly change: ListingChange }
  /** The `@` list of the composer (TH108): at most `most` paths that match `query`; `most` is 1 to 200. */
  | { readonly call: 'files'; readonly thread: string; readonly query: string; readonly most: number }
  | { readonly call: 'models' }
  | { readonly call: 'commands' | 'compact'; readonly thread: string }
  /** The queue of a thread (TH109): only the person changes it. */
  | { readonly call: 'queue'; readonly thread: string; readonly text: string }
  | { readonly call: 'requeue'; readonly thread: string; readonly queued: string; readonly text: string }
  | { readonly call: 'unqueue'; readonly thread: string; readonly queued: string }
  | { readonly call: 'send_queued'; readonly thread: string; readonly queued: string }
  /** The model, the effort or the mode of a thread from its next turn (TH110): only the person. */
  | { readonly call: 'set'; readonly thread: string; readonly model?: string; readonly effort?: Effort; readonly mode?: Mode; readonly speed?: string };

const PROGRAMS: readonly string[] = ['claude_code', 'codex', 'grok'];
const STATES: readonly string[] = ['starting', 'working', 'needs_you', 'idle', 'stopped', 'unknown'];
const MODES: readonly string[] = ['full_access', 'accept_edits', 'ask', 'plan'];
const KINDS: readonly string[] = ['command', 'file_change', 'tool', 'question'];
const EFFORTS: readonly string[] = ['low', 'medium', 'high', 'xhigh', 'max', 'ultra'];

type Fields = Record<string, unknown>;

function isRecord(value: unknown): value is Fields {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function str(value: unknown): string | null {
  return typeof value === 'string' ? value : null;
}

function oneOf<T extends string>(value: unknown, list: readonly string[]): T | null {
  return typeof value === 'string' && list.includes(value) ? (value as T) : null;
}

function strings(value: unknown): readonly string[] | null {
  return Array.isArray(value) && value.every((each) => typeof each === 'string') ? (value as string[]) : null;
}

function rowCapabilities(value: Fields, root: boolean): Pick<RunRow, 'previewFiles' | 'sideChatCapable' | 'localTerminalCapable'> {
  return {
    ...(root && value.preview_files === true ? { previewFiles: true as const } : {}),
    sideChatCapable: value.side_chat_capable === true,
    localTerminalCapable: root && value.local_terminal_capable === true,
  };
}

/** The place of a row in its tree: a parent that is a different runner thread, and a hold of its tree. */
function treeOf(value: Fields, id: string): Pick<RunRow, 'parent' | 'treeHeld'> {
  return {
    ...(isRunnerId(value.parent) && value.parent !== id ? { parent: value.parent } : {}),
    ...(typeof value.tree_held === 'string' && value.tree_held !== '' ? { treeHeld: value.tree_held } : {}),
  };
}

export function runRowFrom(value: unknown): RunRow | null {
  if (!isRecord(value)) return null;
  const id = str(value.id);
  const program = oneOf<Program>(value.program, PROGRAMS);
  const folder = str(value.folder);
  const mode = oneOf<Mode>(value.mode, MODES);
  const state = oneOf<RunState>(value.state, STATES);
  const title = str(value.title);
  const started = typeof value.started === 'string' ? new Date(value.started) : null;
  const open = strings(value.open);
  if (id === null || program === null || folder === null || mode === null || state === null || title === null || open === null) return null;
  if (started === null || Number.isNaN(started.getTime())) return null;
  const lineage = lineageFrom(value.lineage, id);
  return { id, program, folder, mode, model: str(value.model), state, session: str(value.session), title, started, ended: str(value.ended), open, queued: queuedFrom(value.queued), ...(value.queue_paused === true ? { queuePaused: true as const } : {}), lastTurn: lastTurnFrom(value.last_turn), effort: oneOf<Effort>(value.effort, EFFORTS), ...(typeof value.speed === 'string' ? { speed: value.speed } : {}), workspace: workspaceFrom(value.workspace), usage: usageFrom(value.usage), lineage, ...treeOf(value, id), ...rowCapabilities(value, lineage === null) };
}

function questionFrom(value: unknown): Question | null {
  if (!isRecord(value)) return null;
  const key = str(value.key);
  const text = str(value.text);
  const choices = strings(value.choices);
  if (key === null || text === null || choices === null) return null;
  return { key, header: str(value.header), text, choices, many: value.many === true };
}

function askFrom(value: unknown): Ask | null {
  if (!isRecord(value)) return null;
  const kind = oneOf<RequestKind>(value.kind, KINDS);
  const tool = str(value.tool);
  const subject = str(value.subject);
  const sessionRules = strings(value.session_rules) ?? [];
  const questions = Array.isArray(value.questions) ? value.questions.map(questionFrom) : [];
  if (kind === null || tool === null || subject === null || questions.some((each) => each === null)) return null;
  return { kind, tool, subject, diff: str(value.diff), sessionRules, questions: questions as Question[] };
}

function changeFrom(value: Fields): Change | null {
  const request = str(value.request);
  switch (value.change) {
    case 'said': {
      const event = saidFrom(value.event);
      return event === null ? null : { change: 'said', event };
    }
    case 'asked': {
      const ask = askFrom(value.detail);
      return ask === null || request === null ? null : { change: 'asked', request, ask };
    }
    case 'closed': {
      const why = str(value.why);
      return request === null || why === null ? null : { change: 'closed', request, why };
    }
    case 'prompt': {
      const text = str(value.text);
      const source = str(value.source);
      return text === null || source === null ? null : { change: 'prompt', text, source, ...promptFilesFrom(value) };
    }
    case 'state': {
      const state = oneOf<RunState>(value.state, STATES);
      const row = runRowFrom(value.row);
      return state === null || row === null ? null : { change: 'state', state, row };
    }
    default:
      return null;
  }
}

export function updateFrom(value: unknown): Update | null {
  if (!isRecord(value)) return null;
  const thread = str(value.thread);
  if (thread === null || typeof value.seq !== 'number' || !Number.isSafeInteger(value.seq)) return null;
  const change = changeFrom(value);
  return change === null ? null : { thread, seq: value.seq, change };
}

function threadsFrom(value: unknown, holder: unknown): Outcome | null {
  const rows = Array.isArray(value) ? value.map(runRowFrom) : null;
  if (rows === null || rows.some((row) => row === null)) return null;
  const words = str(holder);
  return words === null ? { outcome: 'threads', threads: rows as RunRow[] } : { outcome: 'threads', threads: rows as RunRow[], holder: words };
}

function limitsFrom(limits: unknown): Outcome | null {
  if (!isRecord(limits) || typeof limits.depth !== 'number' || typeof limits.children !== 'number' || typeof limits.running !== 'number') return null;
  return { outcome: 'limits', limits: { depth: limits.depth, children: limits.children, running: limits.running } };
}

function collectionOutcomeFrom(value: Fields): Outcome | null {
  switch (value.outcome) {
    case 'commands':
      return commandsFrom(value);
    case 'models': {
      const models = modelListsFrom(value.models);
      const statuses = modelStatusesFrom(value.programs);
      return models === null ? null : { outcome: 'models', models, ...(statuses === undefined ? {} : { statuses }) };
    }
    case 'listings': {
      const listings = listingsFrom(value.listings);
      return listings === null ? null : { outcome: 'listings', listings };
    }
    case 'earlier':
      return earlierFrom(value.updates, updateFrom);
    case 'local_terminal':
      return terminalFrom(value.terminal);
    case 'profiles':
      return profilesFrom(value.profiles);
    default:
      return folderOutcomeFrom(value) ?? workspaceChangesFrom(value) ?? gitFrom(value);
  }
}

export function outcomeFrom(value: unknown): Outcome | null {
  if (!isRecord(value)) return null;
  switch (value.outcome) {
    case 'projects':
      return projectsFrom(value.projects);
    case 'ok':
      return { outcome: 'ok' };
    case 'started':
      return typeof value.thread === 'string' ? { outcome: 'started', thread: value.thread } : null;
    case 'threads':
      return threadsFrom(value.threads, value.holder);
    case 'limits':
      return limitsFrom(value.limits);
    case 'stopped':
      return { outcome: 'stopped', allEnded: value.all_ended === true };
    case 'attached':
      return attachedFrom(value);
    case 'execution_receipts':
      return executionFrom(value);
    case 'workspace_file':
      return workspaceFileFrom(value.result);
    case 'refused':
      return refusedFrom(value.why);
    default:
      return collectionOutcomeFrom(value);
  }
}
