import { LIMITS } from '../attachments/attach';
import type { LiveThread } from '$lib/agent-threads/live/timeline';
import { programName } from '$lib/agent-threads/thread';
import { draftProjectFolder } from '../../draft/project';
import { ThreadDraft } from '../../draft/thread-draft.svelte';

export const HANDOFF = Symbol('local runner handoff');
type Runner = 'claude_code' | 'codex';
export type Handoff = (runner: Runner, model: string) => void;

const heading = 'Conversation for context only';
const next = 'Next request\n';

// Page-local navigation. Only ids and the boundary of an unchanged context block survive the send.
export class HandoffLinks {
  readonly #parents = new Map<string, { source: string; boundary: number }>();

  constructor(readonly open: (id: string) => void) {}

  record(source: string, id: string, boundary: number): void {
    if (source !== id) this.#parents.set(id, { source, boundary });
  }

  neighbours(id: string, threads: ReadonlyMap<string, LiveThread>) {
    const rows = [];
    for (const [child, { source }] of this.#parents) {
      if (child !== id && source !== id) continue;
      const other = threads.get(child === id ? source : child);
      if (other) rows.push({ row: other.row, source: child === id });
    }
    return rows;
  }

  // Carry the original speakers forward without quoting the previous wrapper as a user message.
  unwrap(id: string, prompt: string): string | undefined {
    const boundary = this.#parents.get(id)?.boundary;
    const end = '\n\n' + next;
    if (!boundary || !prompt.startsWith(heading + '\n\n') || prompt.slice(boundary - end.length, boundary) !== end) return;
    const context = prompt.slice(heading.length + 2, boundary - end.length);
    const request = prompt.slice(boundary);
    return request ? context + '\n\nUser: ' + request : context;
  }
}

interface Destination {
  origin: string;
  request?: string;
  links?: HandoffLinks | null | undefined;
}

// Keep complete messages or leave the editor empty. Never send a partial transcript as the whole conversation.
function dialogue(thread: LiveThread, links: Destination['links']): string | null {
  const messages: string[] = [];
  let length = heading.length + next.length + 2;
  for (const entry of thread.entries) {
    if (entry.kind !== 'prompt' && entry.kind !== 'reply') continue;
    if (!entry.text.trim()) continue;
    const carried = messages.length === 0 && entry.kind === 'prompt' ? links?.unwrap(thread.row.id, entry.text) : undefined;
    const speaker = entry.kind === 'prompt' ? 'User' : programName(thread.row.program);
    const line = carried ?? `${speaker}: ${entry.text}`;
    length += line.length + 2;
    if (length > LIMITS.promptChars) return null;
    messages.push(line);
  }
  return messages.length ? [heading, ...messages, next].join('\n\n') : '';
}

function eligible({ row }: LiveThread, program: Runner): boolean {
  return row.localModel === true && row.state === 'idle' && row.lineage == null && row.parent === undefined
    && row.program !== program && row.program !== 'grok' && row.program !== 'copilot' && row.program !== 'opencode';
}

export function handoffDraft(thread: LiveThread, program: Runner, model: string, destination: Destination): ThreadDraft | null {
  const { origin, request = '', links } = destination;
  const { row } = thread;
  if (!eligible(thread, program)) return null;
  const draft = new ThreadDraft(draftProjectFolder(row.folder));
  draft.localOrigin = origin;
  draft.choice = { program, model, localOrigin: origin, effort: null, mode: 'ask' };
  const text = dialogue(thread, links);
  const fits = text !== null && text.length + request.length <= LIMITS.promptChars;
  const prefix = fits ? text : '';
  draft.handoff = prefix + request;
  if (links) draft.linkHandoff = (id, prompt) => {
    if (draft.choice.program === program && draft.choice.localOrigin === origin) {
      links.record(row.id, id, prompt.startsWith(prefix) ? prefix.length : 0);
    }
  };
  if (!fits && request) {
    draft.handoffNotice = 'Only your unsent request fits. Add a summary before sending.';
  } else if (!fits) {
    draft.handoffNotice = 'The conversation exceeds the draft limit. Nothing was copied. Enter a summary and your request.';
  } else if (thread.dropped > 0 || (thread.firstSeq ?? 0) > 1) {
    draft.handoffNotice = 'Only messages shown in the timeline are included. Earlier turns may be missing.';
  }
  return draft;
}
