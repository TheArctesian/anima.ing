import { admit, draftAttachmentOf, releasePreviews, REFUSAL, type Attachment, type AttachmentSource, type AttachmentState } from './attachments/attach';
import { PENDING_FULL, roomFor } from './run/pending';
import type { ComposerEngine, Message, Outcome } from './engine';
import { boundedExcerpt, contextFits, promptWithContext, type ContextCard, type DraftContext } from './context/context';
import type { Choice } from './picker/catalogue';
import type { ReplyImageProvenance } from './context/reply-context';
import { sendFace, stopAfter, STOP_LANDED_MS, STOP_PENDING_MS, type FollowUp, type SendFace, type StopPhase, type Turn } from './primary/send';

/** The unsent text of each chat, by the key its page gives: it outlives the composer while the window is open. */
// eslint-disable-next-line svelte/prefer-svelte-reactivity -- read once when a composer is made, never by an effect
const kept = new Map<string, Message & { readonly deliveryProblem: string | null }>();

/** One count for every composer: a draft that is opened again keeps its files, and a new file must not take the id of one of them. */
let serial = 0;

const HELD_FOR_MS = 60 * 60 * 1000;
const STILL_READING = 'An attachment is still being read.';
const FAILED_FILE = 'Remove the attachment that failed, then send.';

/** Two choices that say the same model, effort and mode. */
function same(a: Choice, b: Choice | null): boolean {
  return b !== null && a.model === b.model && a.effort === b.effort && a.mode === b.mode;
}

/**
 * What one composer holds and does (03 B.7): the prompt, what is attached, the send that is on its way, the stop
 * that was asked for and the queued message that is open for a change. It calls the engine and nothing else.
 */
export class CardState {
  prompt = $state('');
  attachments = $state<readonly Attachment[]>([]);
  context = $state<readonly ContextCard[]>([]);
  busy = $state(false);
  /** The words of the last failure, shown under the editor until the next try. */
  problem = $state<string | null>(null);
  /** The problem is a send that did not go: its text is back in the editor, and Retry sends it again. */
  unsent = $state(false);
  stop = $state<StopPhase>('none');
  /** The id of the queued message that is open in the composer. */
  editing = $state<string | null>(null);
  /** ⌘ or Ctrl is held: the other follow-up (03 B.7.3). */
  alternate = $state(false);
  /** The choice the person made in the picker that the chat does not say yet. */
  asked = $state<Choice | null>(null);
  followUp: FollowUp = 'steer';

  #engine: () => ComposerEngine;
  #key: string | undefined;
  #aside: Message | null = null;
  #deliveryProblem: string | null = null;
  #before: Choice | null = null;
  #timer: ReturnType<typeof setTimeout> | undefined;
  /** The files go to the runner one after the other: a part is 2 MiB, and a hundred files at one time would hold them all in memory. */
  #line: Promise<void> = Promise.resolve();
  #gone = false;
  /** How each file that the runner holds is given up: by the engine that sent it, which names its chat also when a different chat is open by then. */
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- looked up when a file is given up, never read by an effect
  #drops = new Map<string, (remote: string) => void>();
  #now: () => number;

  constructor(engine: () => ComposerEngine, key: string | undefined, modifier: string, now: () => number = Date.now) {
    this.#engine = engine;
    this.#now = now;
    this.#key = key;
    this.modifier = modifier;
    const draft = key === undefined ? undefined : kept.get(key);
    if (draft !== undefined) {
      this.prompt = draft.prompt;
      this.context = draft.context ?? [];
      this.#deliveryProblem = draft.deliveryProblem;
      this.problem = draft.deliveryProblem;
      // A file that was on its way when the composer went stopped there.
      releasePreviews(draft.attachments.filter((attachment) => attachment.state.state === 'reading'));
      this.attachments = draft.attachments.filter((attachment) => attachment.state.state !== 'reading');
    }
  }

  readonly modifier: string;

  get running(): boolean {
    return this.#engine().phase === 'running';
  }

  get turn(): Turn {
    const engine = this.#engine();
    const states = this.attachments.map((attachment) => attachment.state.state);
    // With neither follow-up, nothing can go into a running turn: the button says why and does nothing.
    const noFollowUp = this.running && this.editing === null && !engine.steer.can && !engine.queue.can ? engine.steer.reason : null;
    const tooLong = this.context.length > 0 && !contextFits(this.prompt, this.context) ? 'Remove some context or shorten your message.' : null;
    const skillFollowUp = (this.running || this.editing !== null) && this.context.some(({ source }) => source.kind === 'codex-skill');
    const blocked = engine.ended ?? (skillFollowUp ? 'Send skills directly when the thread is idle.' : null) ?? noFollowUp ?? tooLong ?? (states.includes('failed') ? FAILED_FILE : states.includes('reading') ? STILL_READING : null);
    return {
      running: this.running,
      filled: this.prompt.trim() !== '' || this.attachments.length > 0 || this.context.length > 0,
      busy: this.busy,
      editing: this.editing !== null,
      followUp: this.followUp,
      alternate: this.alternate,
      steer: engine.steer,
      queue: engine.queue,
      blocked,
    };
  }

  get face(): SendFace {
    return sendFace(this.turn, this.modifier);
  }

  /** Keeps the unsent text for the next time this chat is opened; the text of a queued message is not the chat's. */
  keep(): void {
    if (this.#key === undefined || this.editing !== null) return;
    if (this.prompt === '' && this.attachments.length === 0 && this.context.length === 0) kept.delete(this.#key);
    else kept.set(this.#key, { prompt: this.prompt, attachments: this.attachments, context: this.context, deliveryProblem: this.#deliveryProblem });
  }

  /**
   * The press of the round button, or Enter. A press in the half second after a stop landed does nothing. The editor
   * is emptied at once, so that what is typed while the message goes is the next message; a message that did not go
   * comes back in front of it.
   */
  async submit(alternate: boolean): Promise<void> {
    const face = sendFace({ ...this.turn, alternate }, this.modifier);
    if (face.disabled || this.busy || this.stop === 'landed') return;
    const engine = this.#engine();
    const message: Message = { prompt: this.prompt, attachments: this.attachments, context: this.context };
    const context = this.context.filter(({ source }) => source.kind === 'codex-skill');
    const submitted = { prompt: promptWithContext(message.prompt, this.context), attachments: message.attachments, ...(context.length === 0 ? {} : { context }) };
    const editing = this.editing;
    const aside = this.#aside;
    if (editing === null) this.#deliveryProblem = null;
    this.#endEdit();
    this.#fill(editing === null ? null : aside);
    const went = await this.#run(
      () => (face.action === 'update' && editing !== null ? engine.requeue(editing, submitted) : face.action === 'queue' ? engine.enqueue(submitted) : engine.send(submitted)),
      editing === null && face.action === 'send',
    );
    if (went) {
      // The change is saved: the queue may send the message again. A message that went needs its previews no more.
      if (editing !== null) engine.opened?.(null);
      else if (face.action !== 'queue') releasePreviews(message.attachments);
      return;
    }
    this.#putBack(message, editing, aside);
  }

  /** A message that did not go comes back in front of what was typed meanwhile, and an edit stays open. */
  #putBack(message: Message, editing: string | null, aside: Message | null): void {
    const typed = this.prompt === (editing === null ? '' : (aside?.prompt ?? '')) ? '' : this.prompt;
    // What was attached while the message was on its way stays, after the files of the message.
    this.#fill({ prompt: typed === '' ? message.prompt : `${message.prompt}\n${typed}`, attachments: [...message.attachments, ...this.attachments], context: [...(message.context ?? []), ...this.context] });
    if (editing === null) return;
    this.editing = editing;
    this.#aside = aside;
  }

  /** Stop: it waits for the turn to end for at most ten seconds, then can be pressed again (03 B.7.2). */
  async interrupt(): Promise<void> {
    if (this.stop === 'pending') return;
    this.stop = 'pending';
    this.#after(STOP_PENDING_MS, 'pending', 'timed_out');
    const outcome = await this.#engine().interrupt();
    if (outcome.ok) return;
    this.problem = outcome.words;
    this.stop = 'none';
  }

  /** The turn started or ended: a stop that was asked for has landed, or is forgotten. */
  turned(running: boolean): void {
    const next = stopAfter(this.stop, running);
    // The half second starts when the stop lands, not again at each update of the chat.
    if (next === 'landed' && this.stop !== 'landed') this.#after(STOP_LANDED_MS, 'landed', 'none');
    this.stop = next;
  }

  /**
   * The queued message that is open left the queue (it was sent, or removed elsewhere): its text stays as the chat's
   * unsent text when the chat had none, else the chat's own text comes back (03 3.6).
   */
  orphaned(): void {
    if (this.editing === null) return;
    if (this.#aside !== null && (this.#aside.prompt !== '' || this.#aside.attachments.length > 0 || (this.#aside.context?.length ?? 0) > 0)) {
      this.#giveUp(this.attachments);
      this.#fill(this.#aside);
    }
    this.#endEdit();
    this.#engine().opened?.(null);
    this.keep();
  }

  /** The composer goes away: no timer of it fires after, and the queue is told that a message was left open. */
  dispose(): void {
    clearTimeout(this.#timer);
    if (this.editing !== null) {
      this.#engine().abandoned?.();
      // The change of the queued message is lost, and with it the files that were attached to it.
      this.#giveUp(this.attachments);
      this.attachments = [];
    }
    // A file that is on its way stops at its next part: the page sends for the chat that is open, and that one changed.
    this.#gone = true;
    const unsent = this.attachments.filter((attachment) => attachment.state.state === 'reading');
    if (unsent.length === 0) return;
    releasePreviews(unsent);
    this.attachments = this.attachments.filter((attachment) => !unsent.includes(attachment));
    this.keep();
  }

  /** Attaches the files that fit; `folders`: how many folders came with them, which are refused with words. */
  add(files: readonly File[], folders = 0, source?: AttachmentSource | ReplyImageProvenance): boolean {
    const admitted = admit(this.attachments, files);
    // The engine of this moment sends each of these files: the line of uploads can reach a file after a different chat was opened.
    const engine = this.#engine();
    const sends = engine.upload !== undefined;
    // The unsent files of the other chats wait at the runner too: what it has no room for is refused here, with words.
    const room = sends ? roomFor(this.#waiting(), admitted.taken, (entry) => entry.file.size) : { fits: admitted.taken, over: 0 };
    const taken = room.fits;
    const refused = room.over > 0 ? [...admitted.refused, { words: PENDING_FULL }] : admitted.refused;
    const made = taken.map((entry) => {
      serial += 1;
      const preview = entry.kind === 'image' || entry.kind === 'video' ? URL.createObjectURL(entry.file) : null;
      return draftAttachmentOf(entry, `a${String(serial)}`, preview, { state: sends ? { state: 'reading', sent: 0 } : { state: 'ready' }, source });
    });
    this.attachments = [...this.attachments, ...made];
    this.problem = refused.at(-1)?.words ?? (folders > 0 ? REFUSAL.folders(folders) : null);
    if (!sends) return made.length > 0;
    made.forEach((attachment, at) => {
      const file = taken[at]?.file;
      // A file that throws does not stop the files after it.
      if (file !== undefined) this.#line = this.#line.then(() => this.#upload(attachment, file, engine)).catch(() => undefined);
    });
    return made.length > 0;
  }

  /** The files of this window that the runner holds or is taking: of this composer, of the unsent text that is set aside, and of the other chats. */
  #waiting(): readonly Attachment[] {
    const others = [...kept].flatMap(([key, draft]) => (key === this.#key ? [] : draft.attachments));
    const mine = [...this.attachments, ...(this.#aside?.attachments ?? [])];
    // The runner drops a file that is not sent in one hour: such a file takes no room there.
    const held = (attachment: Attachment): boolean => attachment.held !== undefined && this.#now() - attachment.held < HELD_FOR_MS;
    return [...others.filter(held), ...mine.filter((attachment) => held(attachment) || attachment.state.state === 'reading')];
  }

  canAddContext(target: string): boolean {
    return !this.#gone && target === this.#key && this.editing === null && this.#engine().ended === null;
  }

  addContext(target: string, source: DraftContext): boolean {
    if (!this.canAddContext(target)) return false;
    const next = [...this.context, { id: ++serial, source }];
    if (!boundedExcerpt(source.text) || !contextFits(this.prompt, next)) {
      this.problem = 'This excerpt does not fit in the draft.';
      return false;
    }
    this.context = next;
    this.keep();
    return true;
  }

  removeContext(id: number): void {
    this.context = this.context.filter((card) => card.id !== id);
    this.keep();
  }

  remove(id: string): void {
    const removed = this.attachments.filter((attachment) => attachment.id === id);
    // The reason of a file that did not go leaves with the file.
    if (removed.some((attachment) => attachment.state.state === 'failed' && attachment.state.words === this.problem)) this.problem = null;
    this.#giveUp(removed);
    this.attachments = this.attachments.filter((attachment) => attachment.id !== id);
  }

  /** Files that will not go: their previews are freed, and the runner is told of each that it holds, so that it does not wait there. */
  #giveUp(attachments: readonly Attachment[]): void {
    releasePreviews(attachments);
    for (const attachment of attachments) {
      if (attachment.remote === undefined) continue;
      // A file of an unsent text that was opened again has no engine of its own: the one of now is of the same chat.
      (this.#drops.get(attachment.remote) ?? this.#engine().discard)?.(attachment.remote);
      this.#drops.delete(attachment.remote);
    }
  }

  /** Gives one file to the engine and writes how it went on its attachment; a file that was removed meanwhile is given up by the engine. */
  async #upload(attachment: Attachment, file: File, engine: ComposerEngine): Promise<void> {
    const held = (): boolean => !this.#gone && this.attachments.some((other) => other.id === attachment.id);
    const write = (state: AttachmentState, remote?: string): void => {
      if (held()) this.attachments = this.attachments.map((other) => (other.id === attachment.id ? { ...other, state, ...(remote === undefined ? {} : { remote, held: this.#now() }) } : other));
    };
    if (!held() || engine.upload === undefined) return;
    const went = await engine.upload(file, attachment.mime, { told: (sent) => write({ state: 'reading', sent }), gone: () => !held() }).catch((): { state: 'failed'; words: string } => ({ state: 'failed', words: REFUSAL.empty(attachment.name) }));
    if (went.state === 'sent' && !held()) engine.discard?.(went.id);
    else if (went.state === 'sent') {
      if (engine.discard !== undefined) this.#drops.set(went.id, engine.discard);
      write({ state: 'ready' }, went.id);
    }
    if (went.state !== 'failed' || !held()) return;
    write({ state: 'failed', words: went.words });
    // Also under the editor: the tile of an image has only "Failed", and the reason is the runner's, as when it holds too many files.
    this.problem = went.words;
  }

  /** Opens a queued message in the composer; the chat's own unsent text is set aside (03 3.6). */
  edit(id: string): void {
    const message = this.#engine().queued.find((queued) => queued.id === id);
    if (message === undefined) return;
    if (this.editing === null) this.#aside = { prompt: this.prompt, attachments: this.attachments, context: this.context };
    // The files of the queued message that was open are of no message now: nothing draws them, and the runner must not hold them.
    else this.#giveUp(this.attachments);
    this.editing = id;
    this.#engine().opened?.(id);
    this.prompt = message.prompt;
    this.attachments = [];
    this.context = [];
  }

  cancelEdit(): void {
    if (this.editing === null) return;
    this.#giveUp(this.attachments);
    this.#fill(this.#aside);
    this.#endEdit();
    this.#engine().opened?.(null);
  }

  /** A new choice of the picker: the words of a refusal go under the editor, as those of a send do. */
  async choose(next: Choice): Promise<void> {
    const engine = this.#engine();
    const before = engine.choice;
    if (!(await this.#run(() => engine.choose(next)))) return;
    this.asked = next;
    this.#before = before;
  }

  /**
   * The choice the picker shows. A program can take a change only at its next turn, and the chat says the old one
   * until then: what the person asked for is shown until the chat's own choice moves.
   */
  shownChoice(now: Choice): Choice {
    return this.asked !== null && same(now, this.#before) ? this.asked : now;
  }

  /** The chat's own choice moved: the program has the change, or took a different one. */
  settled(now: Choice): void {
    if (this.asked !== null && !same(now, this.#before)) this.asked = null;
  }

  /** "Send now" and "Remove" of a queued message. */
  queued(id: string, act: 'send' | 'remove'): Promise<boolean> {
    const engine = this.#engine();
    return this.#run(() => (act === 'send' ? engine.sendQueued(id) : engine.unqueue(id)));
  }

  #endEdit(): void {
    this.editing = null;
    this.#aside = null;
  }

  #fill(message: Message | null): void {
    this.prompt = message?.prompt ?? '';
    this.context = message?.context ?? [];
    // A file that was on its way when it was set aside stopped there: it does not come back as one that is read for ever.
    const stopped = (message?.attachments ?? []).filter((attachment) => attachment.state.state === 'reading');
    releasePreviews(stopped);
    this.attachments = (message?.attachments ?? []).filter((attachment) => !stopped.includes(attachment));
    // Also when the composer is gone while a message went: the sent text must not come back as the unsent text.
    this.keep();
  }

  /** One call at a time; a call that throws is a failure with words, and never leaves the composer busy. */
  async #run(call: () => Promise<Outcome>, retry = false): Promise<boolean> {
    if (this.busy) return false;
    this.busy = true;
    this.problem = this.#deliveryProblem;
    this.unsent = false;
    let outcome: Outcome;
    try {
      outcome = await call();
    } catch {
      outcome = { ok: false, words: 'The message could not be sent.' };
    } finally {
      this.busy = false;
    }
    if (!outcome.ok) {
      this.problem = outcome.words;
      if (outcome.delivery === 'unknown') this.#deliveryProblem = outcome.words;
      this.unsent = retry && outcome.delivery !== 'unknown';
    }
    return outcome.ok;
  }

  #after(ms: number, from: StopPhase, to: StopPhase): void {
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => {
      if (this.stop === from) this.stop = to;
    }, ms);
  }
}
