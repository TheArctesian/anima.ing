import { isProgram, programName } from '$lib/agent-threads/thread';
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

/** The newest bot draft of a turn, and the `anima_bot_draft` calls that wait for their result (THR-295). */
interface BotDrafts {
  readonly calls: ReadonlyMap<string, { readonly name: string; readonly input: string }>;
  readonly newest: DraftMessage | null;
}

const NO_DRAFTS: BotDrafts = { calls: new Map(), newest: null };

/** The drafts after one more event of the agent. A turn shows only the draft of the last result that gave one. */
function heard({ calls, newest }: BotDrafts, event: Record<string, unknown>, sequence: string): BotDrafts {
  const id = text(event['id']);
  const name = text(event['name']);
  const input = text(event['input']);
  if (event['kind'] === 'tool_call' && id !== '' && isDraftCall(name, input)) {
    return { calls: new Map([...calls, [id, { name, input }]]), newest };
  }
  const call = event['kind'] === 'tool_output' ? calls.get(id) : undefined;
  if (call === undefined) return { calls, newest };
  const seed = draftOf({ ...call, output: text(event['output']), failed: event['failed'] === true });
  return {
    calls: new Map([...calls].filter(([waiting]) => waiting !== id)),
    newest: seed === null ? newest : { sequence, role: 'bot_draft', seed },
  };
}

interface Told {
  readonly messages: readonly Message[];
  /** The reply as it comes, before the program sends it whole. */
  readonly draft: TextMessage | null;
  /** The bot draft of the open turn; it stays after the reply until the turn ends. */
  readonly bots: BotDrafts;
}

const UNTOLD: Told = { messages: [], draft: null, bots: NO_DRAFTS };

function present<T>(...messages: readonly (T | null)[]): T[] {
  return messages.filter((message) => message !== null);
}

/** The transcript after one more entry; an entry that says nothing changes nothing. */
function told({ messages, draft, bots }: Told, { sequence, content }: ThreadEntry): Told {
  const change = record(content);
  if (change['change'] === 'omitted' || change['change'] === 'prompt') {
    // A prompt starts a turn, so the bot draft of the turn before takes its place.
    const ends = change['change'] === 'prompt';
    return {
      messages: [...messages, ...present<Message>(draft, ends ? bots.newest : null), operatorMessage(sequence, change)],
      draft: null,
      bots: ends ? NO_DRAFTS : bots,
    };
  }
  if (change['change'] !== 'said') return { messages, draft, bots };
  const event = record(change['event']);
  const next = [...messages];
  const rest = appendReply(event, sequence, next, draft);
  const drafts = heard(bots, event, sequence);
  const ended = event['kind'] === 'turn_ended';
  if (ended) next.push(...present(drafts.newest));
  return { messages: next.length === messages.length ? messages : next, draft: rest, bots: ended ? NO_DRAFTS : drafts };
}

/** The messages with the open turn at their end: the reply as it comes, then its bot draft. */
function shown({ messages, draft, bots }: Told): readonly Message[] {
  const open = present<Message>(draft, bots.newest);
  return open.length === 0 ? messages : [...messages, ...open];
}

export function createConversation() {
  const entries: ThreadEntry[] = [];
  let transcript = $state.raw(UNTOLD);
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

  /** Puts earlier entries before the transcript. What the thread asks and does now stays as it is. */
  function prepend(earlier: readonly ThreadEntry[]): void {
    // A reply can start in the earlier entries and end in the later ones, so the whole transcript is told again.
    entries.unshift(...earlier);
    transcript = entries.reduce(told, UNTOLD);
  }

  function append(entry: ThreadEntry): void {
    const { sequence, content } = entry;
    const change = record(content);
    entries.push(entry);
    transcript = told(transcript, entry);
    switch (change['change']) {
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
    get messages(): readonly Message[] { return shown(transcript); },
    get pending(): readonly PendingRequest[] { return [...pending.values()]; },
    acceptSummary,
    append,
    prepend,
  };
}

export function stateLabel(state: string): string {
  switch (state) {
    case 'needs_you': return 'Needs you';
    case 'starting': return 'Starting';
    case 'working': return 'Working';
    // The program ended its turn, as on the desktop.
    case 'idle': return 'Done';
    case 'stopped': return 'Stopped';
    default: return 'Unknown';
  }
}

export function threadTitle({ title, repository, program, activityAt }: ThreadSummary): string {
  const name = title.trim();
  if (!unnamed(name)) return name;
  const source = repository?.trim() || (isProgram(program) ? programName(program) : 'Conversation');
  const at = new SvelteDate(activityAt);
  if (!Number.isFinite(at.getTime())) return source;
  return `${source} · ${at.toLocaleTimeString(undefined, { hour: 'numeric', minute: '2-digit' })}`;
}
