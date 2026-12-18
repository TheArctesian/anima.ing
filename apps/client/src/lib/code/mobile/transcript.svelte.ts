import { unnamed } from './order';
import { SvelteDate, SvelteMap } from 'svelte/reactivity';
import { draftOf, isDraftCall, type BotSeed } from '../bots/draft/draft';
import type { ThreadEntry, ThreadSummary } from './api';

export interface TextMessage {
  readonly sequence: string;
  readonly role: 'you' | 'agent' | 'notice';
  readonly text: string;
}

/** The draft of a bot that the agent gave in its turn (THR-295): a card after the reply. */
export interface DraftMessage {
  readonly sequence: string;
  readonly role: 'bot_draft';
  readonly seed: BotSeed;
}

export type Message = TextMessage | DraftMessage;

export interface PendingRequest {
  readonly kind: string;
  readonly questions: readonly { key: string; text: string; choices: string[]; many: boolean }[];
  readonly id: string;
  readonly sequence: number;
  readonly title: string;
  readonly subject: string;
  readonly diff: string;
}

function record(value: unknown): Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
    ? value as Record<string, unknown>
    : {};
}

function text(value: unknown): string {
  return typeof value === 'string' ? value : '';
}

function requestTitle(kind: unknown): string {
  switch (kind) {
    case 'command': return 'Command approval';
    case 'file_change': return 'File change approval';
    case 'question': return 'Question from the agent';
    case 'tool': return 'Tool approval';
    default: return 'Pending request';
  }
}

function pendingRequest(id: string, sequence: number, value: unknown): PendingRequest {
  const detail = record(value);
  const questions = Array.isArray(detail['questions']) ? detail['questions'] : [];
  return {
    id,
    sequence,
    kind: text(detail['kind']),
    questions: questions.map((value: unknown) => {
      const q = record(value);
      return { key: text(q['key']), text: text(q['text']), choices: Array.isArray(q['choices']) ? q['choices'].filter((v): v is string => typeof v === 'string') : [], many: q['many'] === true };
    }).filter((q) => q.key !== ''),
    title: requestTitle(detail['kind']),
    subject: questions.map((question: unknown) => text(record(question)['text'])).filter(Boolean).join('\n')
      || text(detail['subject']),
    diff: text(detail['diff']),
  };
}

function appendReply(event: Record<string, unknown>, sequence: string, messages: Message[], draft: TextMessage | null): TextMessage | null {
  const reply = text(event['text']);
  switch (event['kind']) {
    case 'text_delta':
      return reply === '' ? draft : { sequence: draft?.sequence ?? sequence, role: 'agent', text: (draft?.text ?? '') + reply };
    case 'message':
      if (reply !== '') messages.push({ sequence: draft?.sequence ?? sequence, role: 'agent', text: reply });
      return null;
    case 'turn_started':
    case 'turn_ended':
      if (draft !== null) messages.push(draft);
      return null;
    default:
      return draft;
  }
}

function attentionCleared(state: string): boolean {
  return state === 'idle' || state === 'starting' || state === 'working' || state === 'stopped';
}

function operatorMessage(sequence: string, change: Record<string, unknown>): TextMessage {
  if (change['change'] === 'prompt') {
    return { sequence, role: 'you', text: text(change['text']) || 'Prompt with attachments' };
  }
  const textForReason = change['reason'] === 'runner_history_gap'
    ? 'Some earlier activity is no longer available on this node.'
    : 'An entry exceeded the sharing limit and was omitted.';
  return { sequence, role: 'notice', text: textForReason };
}

function reconcileOpenRequests(pending: SvelteMap<string, PendingRequest>, value: unknown): void {
  const open = Array.isArray(value) ? value.filter((id): id is string => typeof id === 'string') : [];
  for (const id of pending.keys()) {
    if (!open.includes(id)) pending.delete(id);
  }
}

/**
 * The newest bot draft of a turn: the `anima_bot_draft` calls that wait for their result, and the draft of the last
 * result that gave one. A turn shows only the last (THR-295).
 */
function botDrafts() {
  const calls = new SvelteMap<string, { name: string; input: string }>();
  let newest = $state.raw<DraftMessage | null>(null);
  return {
    get newest() { return newest; },
    heard(event: Record<string, unknown>, sequence: string): void {
      const id = text(event['id']);
      if (event['kind'] === 'tool_call' && id !== '' && isDraftCall(text(event['name']), text(event['input']))) {
        calls.set(id, { name: text(event['name']), input: text(event['input']) });
      } else if (event['kind'] === 'tool_output' && calls.has(id)) {
        const call = calls.get(id);
        calls.delete(id);
        const seed = call === undefined ? null : draftOf({ ...call, output: text(event['output']), failed: event['failed'] === true });
        if (seed !== null) newest = { sequence, role: 'bot_draft', seed };
      }
    },
    /** Ends the turn: its draft, if it gave one, goes to `messages` after its reply. */
    ended(messages: Message[]): void {
      if (newest !== null) messages.push(newest);
      newest = null;
      calls.clear();
    },
  };
}

/** The words of a thread in order: the prompts and notices, the replies, and the newest bot draft of each turn. */
function transcriptWords() {
  const messages = $state<Message[]>([]);
  const drafts = botDrafts();
  let reply = $state.raw<TextMessage | null>(null);
  return {
    get messages(): readonly Message[] {
      const open = [reply, drafts.newest].filter((each) => each !== null);
      return open.length === 0 ? messages : [...messages, ...open];
    },
    /** A prompt of the person, or the notice of an entry that was left out. */
    operator(sequence: string, change: Record<string, unknown>): void {
      if (reply !== null) messages.push(reply);
      reply = null;
      if (change['change'] === 'prompt') drafts.ended(messages);
      messages.push(operatorMessage(sequence, change));
    },
    said(event: Record<string, unknown>, sequence: string): void {
      drafts.heard(event, sequence);
      reply = appendReply(event, sequence, messages, reply);
      if (event['kind'] === 'turn_ended') drafts.ended(messages);
    },
  };
}

export function createConversation() {
  const words = transcriptWords();
  const pending = new SvelteMap<string, PendingRequest>();
  let published = $state.raw<{ summary: ThreadSummary; through: number } | null>(null);
  let streamed = $state.raw<{ state: string; sequence: number } | null>(null);
  let requestsClearedThrough = -1;

  function acceptSummary(summary: ThreadSummary, lastSequence: string): void {
    const through = Number(lastSequence);
    if (published !== null && through < published.through) return;
    // The summary covers status through this sequence; replay still supplies transcript entries.
    published = { summary, through };
    if (streamed !== null && streamed.sequence <= through) streamed = null;
    if (!attentionCleared(summary.state)) return;
    requestsClearedThrough = through;
    for (const request of pending.values()) {
      if (request.sequence <= through) pending.delete(request.id);
    }
  }

  function append({ sequence, content }: ThreadEntry): void {
    const change = record(content);
    switch (change['change']) {
      case 'omitted':
      case 'prompt':
        words.operator(sequence, change);
        break;
      case 'said':
        words.said(record(change['event']), sequence);
        break;
      case 'state': {
        const state = text(change['state']);
        const position = Number(sequence);
        if (state !== '' && position > (published?.through ?? -1)) streamed = { state, sequence: position };
        break;
      }
      case 'asked': {
        const id = text(change['request']);
        const position = Number(sequence);
        if (id !== '' && position > requestsClearedThrough) pending.set(id, pendingRequest(id, position, change['detail']));
        break;
      }
      case 'open_requests':
        reconcileOpenRequests(pending, change['requests']);
        break;
      case 'closed':
        pending.delete(text(change['request']));
        break;
    }
  }

  return {
    get summary() { return published?.summary ?? null; },
    get state() { return streamed?.state ?? published?.summary.state ?? ''; },
    get messages(): readonly Message[] { return words.messages; },
    get pending(): readonly PendingRequest[] { return [...pending.values()]; },
    acceptSummary,
    append,
  };
}

export function stateLabel(state: string): string {
  switch (state) {
    case 'needs_you': return 'Needs you';
    case 'starting': return 'Starting';
    case 'working': return 'Working';
    case 'idle': return 'Idle';
    case 'stopped': return 'Stopped';
    default: return 'Unknown';
  }
}

export function threadTitle({ title, repository, program, activityAt }: ThreadSummary): string {
  const name = title.trim();
  if (!unnamed(name)) return name;
  const source = repository?.trim() || (program === 'claude_code' ? 'Claude Code' : program === 'codex' ? 'Codex' : 'Conversation');
  const at = new SvelteDate(activityAt);
  if (!Number.isFinite(at.getTime())) return source;
  return `${source} · ${at.toLocaleTimeString(undefined, { hour: 'numeric', minute: '2-digit' })}`;
}
