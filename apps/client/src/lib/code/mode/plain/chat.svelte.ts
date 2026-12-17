import { LIMITS } from '../../composer/attachments/attach';
import { cancel, models, send, type Message } from './native';

import { fitsHistory, MAX_ANSWER, MAX_TURNS, readChat, writeChat, type StorageIssue, type Turn } from './record';

const NO_REPLY = 'The model returned no reply. Your message is still in the draft.';
const SEND_FAILED = 'The model could not finish the reply. Your message is still in the draft.';
const CANCEL_FAILED = 'Chat discarded the reply, but the model did not confirm that it stopped.';
export const HISTORY_FULL = 'This chat has reached its local history limit. Clear it to start another conversation.';
const PAINT_DELAY = 32;

const STEPS = new Map([
  ['report', 'Checking available memory and the local runtime…'],
  ['load', 'Preparing the model. The first start can take several minutes.'],
  ['validate', 'Checking the model with a test request…'],
  ['llama.cpp', 'Waiting for the first token from llama.cpp…'],
  ['magnitude', 'Waiting for the first token from Magnitude…'],
  ['rustingstrata', 'Waiting for the first token from RustingStrata…'],
]);

const REFUSALS = new Map([
  ['does_not_fit', 'This model exceeds the memory budget. Try a smaller variant.'],
  ['memory_busy', 'Memory is in use. Wait for another request to finish.'],
  ['load_failed', 'The model could not load. Check the runtime in Hosting → Models.'],
  ['policy_stops', 'The machine’s compute policy prevents this request.'],
  ['wait_timeout', 'The model did not become ready within 15 minutes.'],
  ['queue_full', 'The local queue is full. Try again in a few seconds.'],
  ['no_validated_copy', 'This machine has no usable copy. Check Hosting → Models.'],
  ['hub_unreachable', 'Check the connection to the Hub and try again.'],
  ['endpoint_unsupported', 'This runtime cannot answer chat requests.'],
]);

function messageAfterFailure(refusal: string | undefined): string {
  return refusal === undefined ? SEND_FAILED : `${refusal} Your message is still in the draft.`;
}

export class PlainConversation {
  draft = $state('');
  models = $state.raw<readonly string[]>([]);
  model = $state('');
  listing = $state(false);
  listProblem = $state('');
  messageProblem = $state('');
  progress = $state('');
  cancelling = $state(false);
  turns = $state.raw<readonly Turn[]>([]);
  storageIssue = $state<StorageIssue>();
  pending = $state.raw<Turn | null>(null);

  #closed = false;
  #saved: string | null = null;
  #paint: ReturnType<typeof setTimeout> | undefined;

  constructor(private readonly origin: string, private readonly key: string | null) {}

  restore(): void {
    if (this.key === null) return;
    const found = readChat(this.key);
    this.#saved = found.raw;
    this.storageIssue = found.issue;
    if (found.saved !== null) {
      this.turns = found.saved.turns;
      this.draft = found.saved.draft;
      this.model = this.turns.at(-1)?.model ?? '';
    }
  }

  save(draft: string, turns: readonly Turn[]): void {
    if (draft.length > LIMITS.promptChars) return;
    if (this.key === null || this.storageIssue === 'unreadable' || this.storageIssue === 'changed') return;
    const result = writeChat(this.key, this.#saved, { draft, turns });
    this.#saved = result.raw;
    this.storageIssue = result.issue;
  }

  clear(): boolean {
    if (this.pending !== null || this.cancelling) return false;
    if (this.key !== null) {
      const result = writeChat(this.key, this.#saved, { draft: '', turns: [] });
      this.storageIssue = result.issue;
      if (result.issue !== undefined) return false;
      this.#saved = result.raw;
    }
    this.turns = [];
    this.draft = '';
    this.messageProblem = '';
    return true;
  }

  get historyFull(): boolean {
    return this.turns.length >= MAX_TURNS;
  }

  get historyBlocked(): boolean {
    return this.historyFull || this.storageIssue === 'unreadable' || this.storageIssue === 'changed';
  }

  get draftTooLong(): boolean {
    return this.draft.length > LIMITS.promptChars;
  }

  get canSend(): boolean {
    return !this.listing && !this.historyBlocked && this.models.includes(this.model) && this.pending === null && !this.cancelling
      && this.draft.trim() !== '' && !this.draftTooLong;
  }

  #requested: string | undefined;

  async loadModels(requested?: string): Promise<void> {
    if (requested !== undefined) this.#requested = requested;
    if (this.listing || this.#closed) return;
    this.listing = true;
    this.listProblem = '';
    try {
      const list = await models(this.origin);
      if (this.#closed) return;
      this.models = list;
      if (this.#requested !== undefined) {
        this.model = list.includes(this.#requested) ? this.#requested : '';
        if (!this.model) this.listProblem = 'The selected local model is no longer available.';
        this.#requested = undefined;
      } else if (!list.includes(this.model)) this.model = list[0] ?? '';
    } catch {
      if (this.#closed) return;
      this.models = [];
      this.model = '';
      this.listProblem = 'Could not load local models for this hub.';
    } finally {
      if (!this.#closed) this.listing = false;
    }
  }

  async ask(): Promise<void> {
    if (!this.canSend || this.#closed) return;
    this.save(this.draft, this.turns);
    if (this.historyBlocked) return;
    const turn = { id: crypto.randomUUID(), model: this.model, prompt: this.draft, answer: '' };
    if (!fitsHistory([...this.turns, { ...turn, answer: 'x' }])) {
      this.messageProblem = HISTORY_FULL;
      return;
    }
    this.pending = turn;
    this.progress = 'Requesting a local model…';
    let refusal: string | undefined;
    this.draft = '';
    this.messageProblem = '';
    const history = this.turns.flatMap(({ prompt, answer }): Message[] => [
      { role: 'user', content: prompt },
      { role: 'assistant', content: answer },
    ]);
    try {
      await send({
        origin: this.origin,
        requestId: turn.id,
        model: turn.model,
        messages: [...history, { role: 'user', content: turn.prompt }],
      }, (text) => {
        if (this.pending?.id !== turn.id) return;
        if (turn.answer.length + text.length > MAX_ANSWER) {
          void this.stop('The reply was too large to display. Your message is still in the draft.');
          return;
        }
        this.progress = 'Generating reply…';
        turn.answer += text;
        this.#paint ??= setTimeout(() => {
          this.#paint = undefined;
          if (this.pending?.id === turn.id) this.pending = { ...turn };
        }, PAINT_DELAY);
      }, (stage) => {
        if (this.pending?.id !== turn.id || turn.answer !== '') return;
        this.progress = STEPS.get(stage) ?? this.progress;
        refusal = REFUSALS.get(stage);
      });
      if (this.pending?.id !== turn.id) return;
      const completed = [...this.turns, { ...turn }];
      if (turn.answer.trim() === '' || !fitsHistory(completed)) {
        this.draft = turn.prompt;
        this.messageProblem = turn.answer.trim() === '' ? NO_REPLY
          : 'This reply would exceed the local history limit. Your message is still in the draft.';
      } else {
        this.turns = completed;
      }
    } catch {
      if (this.pending?.id !== turn.id) return;
      this.draft = turn.prompt;
      this.messageProblem = messageAfterFailure(refusal);
    } finally {
      if (this.pending?.id === turn.id) this.#discard();
    }
  }

  async stop(problem = ''): Promise<void> {
    const turn = this.pending;
    if (turn === null) return;
    this.cancelling = true;
    this.draft = turn.prompt;
    this.messageProblem = problem;
    this.#discard();
    try {
      await cancel(turn.id);
    } catch {
      if (!this.#closed) this.messageProblem = CANCEL_FAILED;
    } finally {
      if (!this.#closed) this.cancelling = false;
    }
  }

  close(): void {
    this.#closed = true;
    const id = this.pending?.id;
    this.#discard();
    if (id !== undefined) void cancel(id).catch(() => undefined);
  }

  #discard(): void {
    clearTimeout(this.#paint);
    this.#paint = undefined;
    this.pending = null;
  }
}
