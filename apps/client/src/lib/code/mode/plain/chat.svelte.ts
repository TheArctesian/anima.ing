import { ReplyClock, type ReplyStats } from '../hardware/stats';
import { messageAfterFailure, REFUSALS, STEPS } from './progress';
import { budget, historyCosts } from './context/budget';
import { SummaryReview } from './context/summary.svelte';
import { chatCatalogue } from '../local.svelte';
import type { Catalogue } from '../../composer/picker/catalogue';
import { SvelteMap } from 'svelte/reactivity';
import { Attachments } from './files/attachments.svelte';
import type { ModelFacts } from '../facts';
import { LIMITS } from '../../composer/attachments/attach';
import { cloudModel } from './cloud';
import { cancel, lists, send, type Discover, type LocalList, type SignIns } from './native';

import { fitsHistory, MAX_ANSWER, MAX_TURNS, readChat, writeChat, type StorageIssue, type Turn } from './record';

const NO_REPLY = 'The model returned no reply. Your message is still in the draft.';
const CANCEL_FAILED = 'Chat discarded the reply, but the model did not confirm that it stopped.';
export const HISTORY_FULL = 'This chat has reached its local history limit. Clear it to start another conversation.';
const PAINT_DELAY = 32;

export class PlainConversation {
  readonly stats = new SvelteMap<string, ReplyStats>();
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
  catalogue = $state.raw<Catalogue>(chatCatalogue());
  models = $state.raw<readonly string[]>([]);
  facts = $state.raw<ReadonlyMap<string, ModelFacts>>(new SvelteMap<string, ModelFacts>());
  model = $state('');
  listing = $state(false);
  #catalogProblem = $state('');
  #missing = $state<string>();

  /** The chosen model when it answers outside the machines of the person. */
  cloud = $derived(cloudModel(this.model));

  get listProblem(): string {
    if (this.cloud) return '';
    const missing = cloudModel(this.#missing ?? '');
    if (missing) return `${missing.name} is not available. Check that ${missing.program} is signed in on this computer, then refresh models.`;
    if (this.#catalogProblem) return this.#catalogProblem;
    return this.#missing && !this.model ? 'The selected local model is no longer available.' : '';
  }
  messageProblem = $state('');
  progress = $state('');
  cancelling = $state(false);
  turns = $state.raw<readonly Turn[]>([]);
  storageIssue = $state<StorageIssue>();
  pending = $state.raw<Turn | null>(null);

  readonly summary = new SummaryReview();
  #costs = $derived(historyCosts(this.turns));
  plan = $derived(budget(this.#costs, {
    context: this.facts.get(this.model)?.context, system: this.system,
    prompt: this.draft + this.files.text, images: this.files.images.length,
  }));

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
      this.temperature = found.saved.settings?.temperature ?? null;
      this.turns = found.saved.turns;
      this.draft = found.saved.draft;
      this.model = this.turns.at(-1)?.model ?? '';
      this.system = found.saved.settings?.system ?? '';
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
    this.summary.reset();
    this.stats.clear();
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
      && this.draft.trim() !== '' && !this.files.reading && !this.attachmentProblem && !this.plan.problem;
  }

  #requested: string | undefined;

  selectModel(id: string): void {
    if (this.pending || this.cancelling || this.#closed || !this.models.includes(id)) return;
    this.sharing = '';
    if (this.listing) this.#requested = id;
    else {
      this.#missing = this.#catalogProblem ? id : undefined;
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

    const { local, signIns } = await lists(this.origin, this.discover, () => this.#requested ?? selected, (late) => { this.#late(local, late); });
    if (this.#closed) return;
    this.#offer(local, signIns);
    this.#catalogProblem = local.problem;
    this.#reconcile(this.#requested ?? selected);
    this.#requested = undefined;
    this.listing = false;
  }

  #offered: { local: LocalList; signIns: SignIns | undefined } | undefined;

  /** Without an answer on the sign-ins, the cloud models of the last one stay. */
  #offer(local: LocalList, signIns = this.#offered?.signIns): void {
    this.#offered = { local, signIns };
    this.models = [...local.ids, ...signIns?.ids ?? []];
    this.catalogue = chatCatalogue(local, signIns, (id) => { this.selectModel(id); });
    this.facts = new SvelteMap<string, ModelFacts>([...local.facts ?? [], ...signIns?.facts ?? []]);
  }

  #late(local: LocalList, signIns: SignIns): void {
    // A newer list has its own check.
    if (this.#closed || this.#offered?.local !== local) return;
    this.#offer(local, signIns);
    if (this.cloud && !this.pending) this.#reconcile(this.model);
  }

  #reconcile(wanted: string | undefined): void {
    if (wanted === undefined) {
      if (!this.models.includes(this.model)) this.model = this.models.find((id) => !cloudModel(id)) ?? '';
      return;
    }
    this.model = this.models.includes(wanted) ? wanted : '';
    this.#missing = this.model && !this.#catalogProblem ? undefined : wanted;
  }

  #request(turn: Turn): Parameters<typeof send>[0] {
    const messages = this.summary.messages(this.turns);
    if (this.system.trim()) messages.unshift({ role: 'system', content: this.system });
    messages.push({ role: 'user', content: turn.prompt + this.files.text });
    return {
      origin: this.origin,
      requestId: turn.id,
      model: turn.model,
      messages,
      ...(this.temperature === null || this.cloud ? {} : { temperature: this.temperature }),
      ...this.files.imageInput,
    };
  }

  async ask(): Promise<void> {
    if (!this.canSend || this.#closed) return;
    const previous = this.turns.at(-1)?.model;
    const provider = this.cloud?.provider;
    if ((provider !== undefined && !this.turns.some(({ model }) => cloudModel(model)?.provider === provider))
      || (previous !== undefined && previous !== this.model)
      || (this.system.trim() && this.#systemModel !== this.model)) {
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
    const plan = this.plan;
    this.pending = turn;
    const asking = this.cloud ? `Asking ${this.cloud.name}…` : 'Requesting a local model…';
    this.progress = asking;
    let refusal: string | undefined;
    this.draft = '';
    this.messageProblem = '';
    try {
      if (!plan.count) this.summary.reset();
      else if (!await this.summary.prepare(this, plan, this.origin) || this.pending?.id !== turn.id) return;
      this.progress = asking;

      const clock = new ReplyClock();
      await send(this.#request(turn), (text) => {
        if (this.pending?.id !== turn.id) return;
        if (turn.answer.length + text.length > MAX_ANSWER) {
          void this.stop('The reply was too large to display. Your message is still in the draft.');
          return;
        }
        this.progress = 'Generating reply…';
        clock.receive(text);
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
      const stats = clock.finish(turn.answer, this.facts.get(turn.model));
      this.#complete(turn, stats);
    } catch {
      if (this.pending?.id !== turn.id) return;
      this.draft = turn.prompt;
      this.messageProblem = messageAfterFailure(refusal);
    } finally {
      if (this.pending?.id === turn.id) this.#discard();
    }
  }

  #complete(turn: Turn, stats: ReplyStats): void {
    const completed = [...this.turns, { ...turn }];
    if (turn.answer.trim() === '' || !fitsHistory(completed)) {
      this.draft = turn.prompt;
      this.messageProblem = turn.answer.trim() === '' ? NO_REPLY
        : 'This reply would exceed the local history limit. Your message is still in the draft.';
    } else {
      this.#systemModel = turn.model;
      this.stats.set(turn.id, stats);
      this.turns = completed;
      this.files.clear();
    }
  }

  async stop(problem = ''): Promise<void> {
    const turn = this.pending;
    if (turn === null) return;
    this.cancelling = true;
    this.draft = turn.prompt;
    this.messageProblem = problem;
    const active = this.summary.requestId || turn.id;
    const reviewing = this.summary.review;
    this.#discard();
    try {
      if (!reviewing) await cancel(active);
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
    const id = this.summary.review ? undefined : this.summary.requestId || this.pending?.id;
    this.#discard();
    if (id !== undefined) void cancel(id).catch(() => undefined);
  }

  #discard(): void {
    clearTimeout(this.#paint);
    this.#paint = undefined;
    this.summary.requestId = '';
    this.summary.decide(false);
    this.pending = null;
    this.#resumeSelection();
  }

  #resumeSelection(): void {
    if (this.#requested !== undefined && !this.cancelling && !this.#closed) void this.loadModels();
  }
}
