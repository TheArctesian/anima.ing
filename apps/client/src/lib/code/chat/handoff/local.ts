import { isRunnerId } from '$lib/agent-threads/live/details';
import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
import type { Mode, RunRow } from '$lib/agent-threads/live/run';
import { shownTitle } from '$lib/agent-threads/thread';
import type { Turn } from '../../timeline/turns';

export const HANDOFF_MAX_BYTES = 8192;
export const TARGET = 'claude_code';
export const HANDOFF_MODE = 'plan';
export const UNCONFIRMED = 'The runner did not confirm whether the receiving thread started. Check the thread list before creating another handoff.';
export const NO_SCOPE = 'The stopped Codex thread’s registered worktree is no longer available.';

export interface LocalHandoff {
  readonly source: string;
  readonly title: string;
  readonly sourceMode: Mode;
  readonly worktree: string;
  readonly text: string;
}

export function offersLocalHandoff(row: RunRow): boolean {
  return row.program === 'codex' && row.state === 'stopped' && row.lineage == null &&
    row.localTerminalCapable === true && isRunnerId(row.id) && row.workspace?.kind === 'worktree' &&
    row.workspace.top === row.folder && row.folder.startsWith('/');
}

export function handoffOf(row: RunRow, turn: Turn): LocalHandoff | undefined {
  if (!offersLocalHandoff(row) || turn.sourceTurn === undefined || turn.running || turn.stopped || turn.prompt === null) return undefined;
  const reply = turn.parts.findLast((part) => part.kind === 'reply' && !part.streaming);
  if (reply?.kind !== 'reply' || reply.text.trim() === '') return undefined;
  const text = `Use this selected Codex turn as background for the next request.\n\nPrevious prompt\n${turn.prompt.text}\n\nPrevious reply\n${reply.text}`;
  return { source: row.id, title: shownTitle(row), sourceMode: row.mode, worktree: row.folder, text };
}

export function fitsHandoff(text: string): boolean {
  return new TextEncoder().encode(text).byteLength <= HANDOFF_MAX_BYTES;
}

export function ownsHandoff(live: LiveThreads | null, draft: LocalHandoff): boolean {
  const current = live?.threads.get(draft.source)?.row;
  return live?.linked === true && current !== undefined && offersLocalHandoff(current) && current.folder === draft.worktree;
}

export async function checkHandoff(current: () => LiveThreads | null, draft: LocalHandoff): Promise<boolean> {
  const live = current();
  if (live === null || !ownsHandoff(live, draft)) return false;
  const status = await live.workspaceChanges(draft.source, { scope: 'thread' }).catch(() => undefined);
  return status?.result === 'ready' && current() === live && ownsHandoff(live, draft);
}
