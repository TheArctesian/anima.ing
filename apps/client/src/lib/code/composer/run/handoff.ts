import type { LiveThread } from '$lib/agent-threads/live/timeline';
import { programName } from '$lib/agent-threads/thread';
import { draftProjectFolder } from '../../draft/project';
import { ThreadDraft } from '../../draft/thread-draft.svelte';

export const HANDOFF = Symbol('local runner handoff');
type Runner = 'claude_code' | 'codex';
export type Handoff = (runner: Runner, model: string) => void;

// Keep a bounded excerpt of visible dialogue. Tool calls, reasoning, notices and files stay behind.
function excerpt(thread: LiveThread): string {
  const messages: string[] = [];
  for (let index = thread.entries.length - 1; index >= 0 && messages.length < 6; index--) {
    const entry = thread.entries[index];
    if (entry?.kind !== 'prompt' && entry?.kind !== 'reply') continue;
    const words = entry.text.trim();
    if (!words) continue;
    const speaker = entry.kind === 'prompt' ? 'User' : programName(thread.row.program);
    messages.unshift(`${speaker}: ${words.length > 2000 ? words.slice(0, 2000) + '…' : words}`);
  }
  return messages.length ? ['Recent conversation for context only', ...messages, 'Next request'].join('\n\n') + '\n' : '';
}

export function handoffDraft(thread: LiveThread, program: Runner, model: string, origin: string): ThreadDraft | null {
  const { row } = thread;
  if (!row.localModel || row.state !== 'idle' || row.lineage != null || row.parent !== undefined) return null;
  if (row.program === program || row.program === 'grok') return null;
  const draft = new ThreadDraft(draftProjectFolder(row.folder));
  draft.localOrigin = origin;
  draft.choice = { program, model, localOrigin: origin, effort: null, mode: 'ask' };
  draft.handoff = excerpt(thread);
  return draft;
}
