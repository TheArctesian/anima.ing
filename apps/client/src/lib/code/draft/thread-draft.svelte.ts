import type { CallResult } from '$lib/agent-threads/live/live.svelte';
import type { Action } from '$lib/agent-threads/live/run';
import type { Profile } from '$lib/agent-threads/live/wire/profiles';
import { CAN, cannot } from '../composer/draft';
import type { ComposerEngine, Outcome } from '../composer/engine';
import { builtInCommands } from '../composer/mentions/lists/commands';
import type { MentionSources } from '../composer/mentions/sources';
import { chosen, draftCatalogue, FIRST_CHOICE, type DraftChoice, type DraftModels } from './choice';
import { fitsHandoff, HANDOFF_MODE, NO_SCOPE, TARGET, UNCONFIRMED, type LocalHandoff } from '../chat/handoff/local';

/** What a folder's own project files make the program do with no question (THR-046), as read for that folder. */
export interface FolderNotice {
  readonly folder: string;
  readonly lines: readonly string[];
}

const NO_FOLDER = 'Choose a project first: a thread runs in a folder of this computer.';
const SEND_AGAIN = 'This folder runs things by itself, as the notice above says. Send again to start the thread with them.';
const NOT_CHECKED = 'The project files of this folder could not be checked: they can make the program run commands with no question.';
const NOT_STARTED = 'The thread did not start.';
const NO_FILES = 'Files can be attached after the thread has started.';
const NO_QUEUE = 'The thread has not started: nothing is running for a message to wait for.';
const NO_SEARCH = 'The folder is searched after the thread has started.';
const NO_DICTATE = 'Voice input is not built yet.';
const NO_COMMAND = 'The runner has no such command yet.';

interface HandoffDraft {
  readonly selection: LocalHandoff;
  readonly verify: () => Promise<boolean>;
  readonly uncertain: () => void;
}

const SOURCES: MentionSources = {
  commands: builtInCommands({ model: CAN, clear: cannot(NO_COMMAND) }),
  skills: [],
  files: () => Promise.resolve([]),
  search: cannot(NO_SEARCH),
};

/** How the Start choice names a profile: the usual folder by that name, a named one with its description. */
export function accountWords(profile: Profile): string {
  const name = profile.handle === 'usual' ? 'Usual account' : profile.handle;
  return profile.description === null ? name : `${name}: ${profile.description}`;
}

const refused = (words: string) => (): Promise<Outcome> => Promise.resolve({ ok: false, words });

/**
 * A thread that is not started yet (T3 Code's draft thread): the project it will run in and the program, model, effort
 * and access that the composer's pickers set. The first send starts it with the prompt; nothing else is asked.
 */
export class ThreadDraft {
  folder = $state<string | null>(null);
  /**
   * No project (T3 Code's scratch draft): the runner starts the thread in a folder of its own under `~/Anima Scratch`
   * (`start` with an empty folder, THR-041). A draft with no folder starts so; choosing a project ends it.
   */
  scratch = $state(false);
  choice = $state<DraftChoice>(FIRST_CHOICE);
  /** The account profiles of this computer (R-784), as the runner listed them. */
  profiles = $state<readonly Profile[]>([]);
  /** The profile that the person chose, with its program; none, or one of a different program, is the default. */
  account = $state<Pick<Profile, 'program' | 'handle'> | null>(null);
  /** The notice of the last folder that was read, shown over the composer until the start. */
  notice = $state<FolderNotice | null>(null);

  handoffUncertain = $state(false);

  constructor(folder: string | null, readonly handoff?: HandoffDraft) {
    this.folder = handoff?.selection.worktree ?? folder;
    this.scratch = this.folder === null;
    if (handoff !== undefined) this.choice = { program: TARGET, mode: HANDOFF_MODE, model: null, effort: null };
  }

  /** The profiles of the chosen program, when it has more than its usual folder: else there is nothing to choose. */
  get accounts(): readonly Profile[] {
    const own = this.profiles.filter((profile) => profile.program === this.choice.program);
    return own.length > 1 ? own : [];
  }

  /** The handle of the profile that the start uses: the chosen one of this program, else its default. */
  get accountHandle(): string | null {
    const { program } = this.choice;
    if (this.account?.program === program) return this.account.handle;
    return this.accounts.find((profile) => profile.default)?.handle ?? null;
  }

  /** The person chooses the profile `handle` of the chosen program. */
  chooseAccount(handle: string): void {
    this.account = { program: this.choice.program, handle };
  }

  /** The draft starts in `folder`, a project of this computer. */
  inFolder(folder: string): void {
    if (this.handoff !== undefined) return;
    this.folder = folder;
    this.scratch = false;
  }

  /** The draft starts with no project, in a scratch folder the runner makes. */
  /** The "Add project" palette is open over the draft. */
  adding = $state(false);
  /** The prompt of the send that is starting the thread: the page shows it at once, with the program at work. */
  sent = $state<{ readonly text: string; readonly at: Date } | null>(null);

  /** Opens the "Add project" palette (T3's Sources); the draft is kept. */
  addProject(): this {
    if (this.handoff === undefined) this.adding = true;
    return this;
  }

  withoutProject(): void {
    if (this.handoff !== undefined) return;
    this.folder = null;
    this.scratch = true;
  }

  /** The composer's engine for this draft: `call` is the runner, `started` takes the new thread, `retry` asks for the models again. */
  engine(call: (action: Action) => Promise<CallResult>, started: (thread: string) => void, models: DraftModels, retry?: () => void): ComposerEngine {
    const picked = draftCatalogue(this.choice, models);
    const catalogue = this.handoff === undefined ? picked.catalogue : {
      ...picked.catalogue,
      providers: picked.catalogue.providers.filter(({ id }) => id === TARGET),
      models: picked.catalogue.models.filter(({ provider }) => provider === TARGET),
      modes: picked.catalogue.modes.filter(({ id }) => id === HANDOFF_MODE),
    };
    return {
      phase: 'idle',
      ended: null,
      send: async (message) => (message.attachments.length > 0 ? { ok: false, words: NO_FILES } : this.#start(message.prompt, call, started)),
      interrupt: () => Promise.resolve({ ok: true }),
      attach: cannot(NO_FILES),
      dictate: cannot(NO_DICTATE),
      steer: CAN,
      queue: cannot(NO_QUEUE),
      queued: [],
      enqueue: refused(NO_QUEUE),
      requeue: refused(NO_QUEUE),
      unqueue: refused(NO_QUEUE),
      sendQueued: refused(NO_QUEUE),
      pick: CAN,
      catalogue,
      choice: picked.choice,
      ...(retry === undefined ? {} : { askModels: retry }),
      choose: (next) => {
        const choice = chosen(this.choice, next);
        if (this.handoff !== undefined && (choice.program !== TARGET || choice.mode !== HANDOFF_MODE)) {
          return Promise.resolve({ ok: false, words: 'This handoff starts in Claude Code Plan mode.' });
        }
        this.choice = choice;
        return Promise.resolve({ ok: true });
      },
      sources: SOURCES,
    };
  }

  /** The runner's start of this draft in `folder` with `prompt`, from `choice`, the choices that the person made. */
  #startCall(folder: string, prompt: string, choice: DraftChoice): Action {
    const { program, model, effort, mode, speed } = choice;
    // Only a choice of this program is sent: a start that names none uses the runner's default (R-784).
    const profile = this.account?.program === program ? this.account.handle : undefined;
    return { call: 'start', program, folder, mode, model, effort, prompt, ...(speed === undefined ? {} : { speed }), ...(profile === undefined ? {} : { profile }) };
  }

  /**
   * Starts the thread. The folder is read first: when its files run something by themselves the notice is shown and
   * the next send starts (OD-THR21: project settings are honoured, with a notice).
   */
  async #start(prompt: string, call: (action: Action) => Promise<CallResult>, started: (thread: string) => void): Promise<Outcome> {
    if (this.handoffUncertain) return { ok: false, words: UNCONFIRMED };
    const handoff = this.handoff;
    if (handoff !== undefined && !fitsHandoff(prompt)) return { ok: false, words: 'Shorten the handoff draft before sending.' };
    const folder = handoff?.selection.worktree ?? (this.scratch ? '' : this.folder);
    if (folder === null) return { ok: false, words: NO_FOLDER };
    if (!await this.#checkedFolder(folder, call)) return { ok: false, words: SEND_AGAIN };
    if (handoff !== undefined && !await handoff.verify()) return { ok: false, words: NO_SCOPE };
    return this.#sendStart(folder, prompt, call, started);
  }

  /** A folder notice is shown before the next send can start the thread (OD-THR21). */
  async #checkedFolder(folder: string, call: (action: Action) => Promise<CallResult>): Promise<boolean> {
    if (folder === '' || this.notice?.folder === folder) return true;
    const read = await call({ call: 'folder', folder });
    const lines = !read.ok ? [NOT_CHECKED] : read.outcome.outcome === 'folder' ? read.outcome.notice : [];
    this.notice = { folder, lines };
    return lines.length === 0;
  }

  async #sendStart(folder: string, prompt: string, call: (action: Action) => Promise<CallResult>, started: (thread: string) => void): Promise<Outcome> {
    const handoff = this.handoff;
    const choice: DraftChoice = handoff === undefined ? this.choice : { ...this.choice, program: TARGET, mode: HANDOFF_MODE };
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- the time of the send: read once, never changed
    this.sent = { text: prompt, at: new Date() };
    const result = await call(this.#startCall(folder, prompt, choice));
    if (result.ok && result.outcome.outcome === 'started') {
      started(result.outcome.thread);
      return { ok: true };
    }
    this.sent = null;
    if (handoff !== undefined && (result.ok || result.delivery === 'unknown')) {
      this.handoffUncertain = true;
      handoff.uncertain();
      return { ok: false, words: UNCONFIRMED };
    }
    if (!result.ok) {
      // The files can change before the next send: it reads them again.
      this.notice = null;
      return result;
    }
    return { ok: false, words: NOT_STARTED };
  }
}
