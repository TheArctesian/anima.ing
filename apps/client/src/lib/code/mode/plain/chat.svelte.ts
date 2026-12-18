import { localRows } from '../local.svelte';
import type { Catalogue } from '../../composer/picker/catalogue';
import { CAN } from '../../composer/draft';
import { SvelteMap } from 'svelte/reactivity';
import { Attachments } from './files/attachments.svelte';
import type { ModelFacts } from '../facts';
import { LIMITS } from '../../composer/attachments/attach';
import { cancel, models, send, type Discover, type Message } from './native';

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
  readonly files = new Attachments();
  draft = $state('');
  #system = $state('');
  #systemModel = '';
  get system(): string { return this.#system; }
  set system(value: string) {
    if (!this.#system.trim()) this.#systemModel = this.model;
    this.#system = value;
  }
  sharing = $state('');

  temperature = $state<number | null>(null);

  get customized(): boolean {
    return this.system !== '' || this.temperature !== null;
  }
  catalogue = $state.raw<Catalogue>({ providers: [{ id: 'local', name: 'Local', icon: 'laptop', can: CAN }], modes: [], models: [] });
  models = $state.raw<readonly string[]>([]);
  facts = $state.raw<ReadonlyMap<string, ModelFacts>>(new SvelteMap<string, ModelFacts>());
  model = $state('');
  listing = $state(false);
  #catalogProblem = $state('');
  #missing = $state<string>();

  get listProblem(): string {
    if (this.#catalogProblem) return this.#catalogProblem;
    return this.#missing && !this.model ? 'The selected local model is no longer available.' : '';
  }
  messageProblem = $state('');
  progress = $state('');
  cancelling = $state(false);
  turns = $state.raw<readonly Turn[]>([]);
  storageIssue = $state<StorageIssue>();
  pending = $state.raw<Turn | null>(null);

  #closed = false;
  #saved: string | null = null;
  #paint: ReturnType<typeof setTimeout> | undefined;

  constructor(private readonly origin: string, private readonly key: string | null, private readonly discover?: Discover) {}

  restore(): void {
    if (this.key === null) return;
    const found = readChat(this.key);
    this.#saved = found.raw;
    this.storageIssue = found.issue;
    if (found.saved !== null) {
      this.system = found.saved.settings?.system ?? '';
      this.temperature = found.saved.settings?.temperature ?? null;
      this.turns = found.saved.turns;
      this.draft = found.saved.draft;
      this.model = this.turns.at(-1)?.model ?? '';
    }
  }

  save(draft: string, turns: readonly Turn[]): void {
    if (draft.length > LIMITS.promptChars) return;
    if (this.key === null || this.storageIssue === 'unreadable' || this.storageIssue === 'changed') return;
    const custom = this.customized ? { settings: { system: this.system, temperature: this.temperature } } : {};
    const result = writeChat(this.key, this.#saved, { draft, turns, ...custom });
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
    this.sharing = '';
    this.files.clear();
    this.turns = [];
    this.system = '';
    this.temperature = null;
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

  get attachmentProblem(): string {
    if (this.files.images.length && !this.facts.get(this.model)?.capabilities.includes('vision')) return 'Choose a model with vision or remove the images.';
    if (this.files.text.length + this.draft.length > LIMITS.promptChars) return 'Keep the message and attached text under 120,000 characters.';
    return this.files.problem;
  }

  get canSend(): boolean {
    return !this.listing && this.listProblem === '' && !this.historyBlocked && this.models.includes(this.model) && this.pending === null && !this.cancelling
      && this.draft.trim() !== '' && !this.files.reading && !this.attachmentProblem;
  }

  #requested: string | undefined;

  selectModel(id: string): void {
    if (this.pending || this.cancelling || this.#closed || !this.models.includes(id)) return;
    this.sharing = '';
    if (this.listing) this.#requested = id;
    else {
      this.#missing = undefined;
      this.model = id;
    }
  }

  async loadModels(requested?: string): Promise<void> {
    if (requested !== undefined) this.#requested = requested;
    if (this.listing || this.pending || this.cancelling || this.#closed) return;
    const selected = this.#catalogProblem ? this.#missing : this.model || this.#missing;
    this.sharing = '';
    this.listing = true;
    this.#catalogProblem = '';

    const result = await models(this.origin, this.discover);
    const { ids, problem, facts } = result;
    if (this.#closed) return;
    this.models = ids;
    this.catalogue = { ...this.catalogue, models: localRows(result, (id) => { this.selectModel(id); }) };
    this.facts = facts ?? new SvelteMap<string, ModelFacts>();
    this.#catalogProblem = problem;
    this.#reconcile(this.#requested ?? selected);
    this.#requested = undefined;
    this.listing = false;
  }

  #reconcile(wanted: string | undefined): void {
    if (wanted === undefined) {
      if (!this.models.includes(this.model)) this.model = this.models[0] ?? '';
      return;
    }
    this.model = this.models.includes(wanted) ? wanted : '';
    this.#missing = this.model && !this.#catalogProblem ? undefined : wanted;
  }

  #request(turn: Turn): Parameters<typeof send>[0] {
    const messages = this.turns.flatMap(({ prompt, answer }): Message[] => [
      { role: 'user', content: prompt },
      { role: 'assistant', content: answer },
    ]);
    if (this.system.trim()) messages.unshift({ role: 'system', content: this.system });
    messages.push({ role: 'user', content: turn.prompt + this.files.text });
    return {
      origin: this.origin,
      requestId: turn.id,
      model: turn.model,
      messages,
      ...(this.temperature === null ? {} : { temperature: this.temperature }),
      ...this.files.imageInput,
    };
  }

  async ask(): Promise<void> {
    if (!this.canSend || this.#closed) return;
    const previous = this.turns.at(-1)?.model;
    if ((previous !== undefined && previous !== this.model)
      || (!previous && this.system.trim() && this.#systemModel !== this.model)) {
      this.sharing = this.model;
      return;
    }
    await this.#send();
  }

  async confirmShare(): Promise<void> {
    const destination = this.sharing;
    this.sharing = '';
    if (destination && destination === this.model && this.canSend && !this.#closed) await this.#send();
  }

  async #send(): Promise<void> {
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
    try {
      await send(this.#request(turn), (text) => {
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
        this.files.clear();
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
      if (!this.#closed) {
        this.cancelling = false;
        this.#resumeSelection();
      }
    }
  }

  close(): void {
    this.#closed = true;
    this.files.clear();
    const id = this.pending?.id;
    this.#discard();
    if (id !== undefined) void cancel(id).catch(() => undefined);
  }

  #discard(): void {
    clearTimeout(this.#paint);
    this.#paint = undefined;
    this.pending = null;
    this.#resumeSelection();
  }

  #resumeSelection(): void {
    if (this.#requested !== undefined && !this.cancelling && !this.#closed) void this.loadModels();
  }
}
