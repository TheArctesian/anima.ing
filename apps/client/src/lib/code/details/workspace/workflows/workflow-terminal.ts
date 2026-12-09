import type { ScriptRunStatus } from '$lib/agent-threads/workspace/execution/project-scripts';
import type { TerminalCalls } from '../../../panel/terminal/local/calls';

interface WorkflowTerminal {
  readonly thread: string;
  readonly worktree: string;
  readonly session: string;
}

export async function workflowEvidence(calls: TerminalCalls, thread: string): Promise<ReadonlySet<string> | undefined> {
  const reply = await calls.call({ kind: 'list_session_history', thread });
  return reply.kind === 'session_history' ? new Set([...reply.running, ...reply.completed]) : undefined;
}

export async function workflowTerminalStatus(calls: TerminalCalls, { thread, worktree, session }: WorkflowTerminal): Promise<ScriptRunStatus | undefined> {
  const reply = await calls.call({ kind: 'project_scripts', thread, worktree, action: { kind: 'status', session } });
  return reply.kind === 'script_status' && reply.session === session ? reply.status : undefined;
}

export async function cancelWorkflowTerminal(calls: TerminalCalls, owner: WorkflowTerminal, current: () => boolean): Promise<string> {
  const status = await workflowTerminalStatus(calls, owner);
  if (!current()) return '';
  if (status === undefined || status.kind === 'unconfirmed') return 'The running step could not be confirmed. Check its terminal receipt before continuing.';
  if (status.kind !== 'submitted') return '';
  const { thread, session } = owner;
  const reply = await calls.call({ kind: 'session', thread, session, command: { kind: 'close' } });
  if (reply.kind === 'ready') return '';
  if (reply.kind === 'refused' && reply.delivery !== 'unknown') return reply.words;
  return 'Cancellation was not confirmed. Check the terminal receipt before continuing.';
}
