import { scriptFrom, type ProjectScript } from './project-scripts';
import { terminalIdentifier } from './terminal-id';

export interface StepDraft {
  readonly name: string;
  readonly script: string;
  readonly revision: string;
}

export type StepState =
  | { readonly state: 'pending' }
  | { readonly state: 'reserved'; readonly attempt: string }
  | { readonly state: 'reported'; readonly attempt: string; readonly result: 'passed' | 'failed'; readonly exit_code?: number }
  | { readonly state: 'effects_unconfirmed'; readonly attempt: string; readonly acknowledged: boolean };

export interface WorkflowStep {
  readonly id: string;
  readonly draft: StepDraft;
  readonly state: StepState;
}

interface WorkflowControl {
  readonly paused: boolean;
  readonly revision: number;
}

export interface Workflow {
  readonly id: string;
  readonly name: string;
  readonly steps: readonly WorkflowStep[];
  readonly control?: WorkflowControl;
}

type WorkflowRequest =
  | { readonly kind: 'list'; readonly thread: string }
  | { readonly kind: 'create'; readonly thread: string; readonly id: string; readonly name: string; readonly steps: readonly StepDraft[] }
  | { readonly kind: 'set_paused'; readonly thread: string; readonly id: string; readonly paused: boolean; readonly expected: number }
  | { readonly kind: 'read'; readonly thread: string; readonly id: string }
  | { readonly kind: 'prepare'; readonly thread: string; readonly id: string; readonly step: string }
  | { readonly kind: 'run'; readonly thread: string; readonly id: string; readonly step: string; readonly session: string }
  | { readonly kind: 'acknowledge'; readonly thread: string; readonly id: string; readonly step: string; readonly attempt: string };

export interface WorkflowAction {
  readonly call: 'local_workflow';
  readonly workflow: WorkflowRequest;
}

export type WorkflowReply =
  | { readonly kind: 'listed'; readonly workflows: readonly Workflow[] }
  | { readonly kind: 'saved'; readonly state: Workflow }
  | { readonly kind: 'prepared'; readonly step: string; readonly session: string; readonly script: ProjectScript }
  | { readonly kind: 'refused'; readonly words: string };

export interface WorkflowOutcome {
  readonly outcome: 'local_workflow';
  readonly workflow: WorkflowReply;
}

function record(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === 'object' && !Array.isArray(value);
}

function title(value: unknown): value is string {
  return typeof value === 'string' && value.trim().length > 0 && value.length <= 320;
}

function stateFrom(value: unknown): StepState | null {
  if (!record(value)) return null;
  const { state, attempt, acknowledged } = value;
  if (state === 'pending') return { state };
  if (!terminalIdentifier(attempt)) return null;
  if (state === 'reserved') return { state, attempt };
  if (state === 'effects_unconfirmed' && typeof acknowledged === 'boolean') return { state, attempt, acknowledged };
  return state === 'reported' ? reportedFrom(value, attempt) : null;
}

function reportedFrom(value: Record<string, unknown>, attempt: string): StepState | null {
  const state = 'reported';
  const { result, exit_code } = value;
  if (result !== 'passed' && result !== 'failed') return null;
  if (exit_code === undefined) return { state, attempt, result };
  if (typeof exit_code !== 'number' || !Number.isInteger(exit_code) || exit_code < 0 || exit_code > 255 || (exit_code === 0) !== (result === 'passed')) return null;
  return { state, attempt, result, exit_code };
}

function stepFrom(value: unknown): WorkflowStep | null {
  if (!record(value) || !terminalIdentifier(value.id) || !record(value.draft)) return null;
  const { name, script, revision } = value.draft;
  const state = stateFrom(value.state);
  if (!title(name) || !terminalIdentifier(script) || !terminalIdentifier(revision) || state === null) return null;
  return { id: value.id, draft: { name, script, revision }, state };
}

function collection<T extends { id: string }>(items: unknown, read: (item: unknown) => T | null): readonly T[] | null {
  if (!Array.isArray(items) || items.length > 8) return null;
  const found: T[] = [];
  const ids = new Set<string>();
  for (const item of items as readonly unknown[]) {
    const result = read(item);
    if (result === null || ids.has(result.id)) return null;
    ids.add(result.id);
    found.push(result);
  }
  return found;
}

function definitionFrom(value: unknown): Workflow | null {
  if (!record(value) || !terminalIdentifier(value.id) || !title(value.name)) return null;
  const steps = collection(value.steps, stepFrom);
  if (steps === null || steps.length === 0) return null;
  const definition = { id: value.id, name: value.name, steps };
  if (value.control === undefined) return definition;
  return controlFrom(value.control, definition);
}

function controlFrom(value: unknown, workflow: Workflow): Workflow | null {
  if (!record(value)) return null;
  const { paused, revision } = value;
  if (typeof paused !== 'boolean' || typeof revision !== 'number' || !Number.isInteger(revision) || revision < 0 || revision > 0xffff_ffff) return null;
  return { ...workflow, control: { paused, revision } };
}

function replyFrom(value: unknown): WorkflowReply | null {
  if (!record(value)) return null;
  switch (value.kind) {
    case 'listed': {
      const workflows = collection(value.workflows, definitionFrom);
      return workflows === null ? null : { kind: 'listed', workflows };
    }
    case 'saved': {
      const state = definitionFrom(value.state);
      return state === null ? null : { kind: 'saved', state };
    }
    case 'prepared': {
      const script = scriptFrom(value.script);
      return script === null || !terminalIdentifier(value.step) || !terminalIdentifier(value.session)
        ? null : { kind: 'prepared', step: value.step, session: value.session, script };
    }
    case 'refused':
      return typeof value.words === 'string' && value.words.length > 0 && value.words.length <= 600
        ? { kind: 'refused', words: value.words } : null;
    default:
      return null;
  }
}

export function workflowFrom(value: unknown): WorkflowOutcome | null {
  const workflow = replyFrom(value);
  return workflow === null ? null : { outcome: 'local_workflow', workflow };
}
