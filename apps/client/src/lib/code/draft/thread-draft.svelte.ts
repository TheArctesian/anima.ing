import type { ProjectFormSource } from '../add-project/sources';
import type { CallResult } from '$lib/agent-threads/live/live.svelte';
import type { Action } from '$lib/agent-threads/live/run';
import type { Profile } from '$lib/agent-threads/live/wire/profiles';
import { LIMITS } from '../composer/attachments/attach';
import { CAN, cannot } from '../composer/draft';
import type { ComposerEngine, Message, Outcome } from '../composer/engine';
import { builtInCommands } from '../composer/mentions/lists/commands';
import type { MentionSources } from '../composer/mentions/sources';
import { upload, type AttachCall } from '../composer/run/upload';
import { chosen, draftCatalogue, FIRST_CHOICE, type DraftChoice, type DraftModels } from './choice';

/** What a folder's own project files make the program do with no question (THR-046), as read for that folder. */
export interface FolderNotice {
  readonly folder: string;
  readonly lines: readonly string[];
}

const NO_FOLDER = 'Choose a project first: a thread runs in a folder of this computer.';
const SEND_AGAIN = 'This folder runs things by itself, as the notice above says. Send again to start the thread with them.';
const NOT_CHECKED = 'The project files of this folder could not be checked: they can make the program run commands with no question.';
const NOT_STARTED = 'The thread did not start.';
const MISSING_FILE = 'An attachment could not be uploaded. Remove it and attach it again.';
const NO_QUEUE = 'The thread has not started: nothing is running for a message to wait for.';
const NO_SEARCH = 'The folder is searched after the thread has started.';
const NO_DICTATE = 'Voice input is not built yet.';
const NO_COMMAND = 'The runner has no such command yet.';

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
  readonly #attachmentKey = crypto.randomUUID();
  folder = $state<string | null>(null);
  /**
   * No project (T3 Code's scratch draft): the runner starts the thread in a folder of its own under `~/Anima Scratch`
   * (`start` with an empty folder, THR-041). A draft with no folder starts so; choosing a project ends it.
   */
  scratch = $state(false);
  localOrigin?: string;
  handoff?: string;
  linkHandoff?: (id: string, prompt: string) => void;
  handoffNotice?: string;
  choice = $state<DraftChoice>(FIRST_CHOICE);
  /** The account profiles of this computer (R-784), as the runner listed them. */
  profiles = $state<readonly Profile[]>([]);
  /** The profile that the person chose, with its program; none, or one of a different program, is the default. */
  account = $state<Pick<Profile, 'program' | 'handle'> | null>(null);
  /** The notice of the last folder that was read, shown over the composer until the start. */
  notice = $state<FolderNotice | null>(null);

  constructor(folder: string | null) {
    this.folder = folder;
    this.scratch = folder === null;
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
    this.folder = folder;
    this.scratch = false;
  }

  /** The draft starts with no project, in a scratch folder the runner makes. */
  /** The "Add project" palette is open over the draft. */
  adding = $state(false);
  projectForm = $state<ProjectFormSource | null>(null);

  newProject(): this {
    this.projectForm = 'new';
    return this;
  }
  /** The prompt of the send that is starting the thread: the page shows it at once, with the program at work. */
  sent = $state<{ readonly text: string; readonly at: Date } | null>(null);

  /** Opens the "Add project" palette (T3's Sources); the draft is kept. */
  addProject(): this {
    this.adding = true;
    return this;
  }

  withoutProject(): void {
    this.folder = null;
    this.scratch = true;
  }

  /** The composer's engine for this draft: `call` is the runner, `started` takes the new thread, `retry` asks for the models again. */
  engine(call: (action: Action) => Promise<CallResult>, started: (thread: string) => void, models: DraftModels, retry?: () => void): ComposerEngine {
    const attach: AttachCall = (action) => action.call === 'attach'
      ? call({ ...action, thread: this.#attachmentKey, draft: true })
      : call({ ...action, thread: this.#attachmentKey });
    return {
      phase: 'idle',
      ended: null,
      send: (message) => this.handoff !== undefined && message.prompt.length > LIMITS.promptChars
        ? refused('Shorten the conversation or your request to fit the draft limit.')()
        : this.#start(message, call, started),
      interrupt: () => Promise.resolve({ ok: true }),
      attach: CAN,
      upload: (file, mime, watch) => upload(attach, file, mime, watch),
      discard: (attachment) => { void attach({ call: 'unattach', attachment }); },
      dictate: cannot(NO_DICTATE),
      steer: CAN,
      queue: cannot(NO_QUEUE),
      queued: [],
      enqueue: refused(NO_QUEUE),
      requeue: refused(NO_QUEUE),
      unqueue: refused(NO_QUEUE),
      sendQueued: refused(NO_QUEUE),
      pick: CAN,
      ...draftCatalogue(this.choice, models),
      ...(retry === undefined ? {} : { askModels: retry }),
      choose: (next) => {
        if (next.provider === 'local' && this.localOrigin === undefined) return refused('Local models are unavailable.')();
        this.choice = chosen(this.choice, next, this.localOrigin);
        return Promise.resolve({ ok: true });
      },
      sources: SOURCES,
    };
  }

  /** The runner's start of this draft in `folder` with `prompt`, from the choices that the person made. */
  #startCall(folder: string, prompt: string, attachments: readonly string[]): Action {
    const { program, model, effort, mode, speed } = this.choice;
    // Only a choice of this program is sent: a start that names none uses the runner's default (R-784).
    const profile = this.account?.program === program ? this.account.handle : undefined;
    return {
      call: 'start', program, folder, mode, effort, prompt,
      ...(this.choice.localOrigin === undefined || model === null ? { model } : {
        model: null, provider_address: { local: { origin: this.choice.localOrigin, model } },
      }),
      ...(speed === undefined ? {} : { speed }),
      ...(profile === undefined ? {} : { profile }),
      ...(attachments.length === 0 ? {} : { draft: this.#attachmentKey, attachments }),
    };
  }

  /**
   * Starts the thread. The folder is read first: when its files run something by themselves the notice is shown and
   * the next send starts (OD-THR21: project settings are honoured, with a notice).
   */
  async #start(message: Message, call: (action: Action) => Promise<CallResult>, started: (thread: string) => void): Promise<Outcome> {
    const { prompt } = message;
    const attachments = message.attachments.flatMap(({ remote }) => remote === undefined ? [] : [remote]);
    if (attachments.length !== message.attachments.length) return { ok: false, words: MISSING_FILE };
    const folder = this.scratch ? '' : this.folder;
    if (folder === null) return { ok: false, words: NO_FOLDER };
    // A scratch folder is new and empty: it has no project files to read.
    if (folder !== '' && this.notice?.folder !== folder) {
      const read = await call({ call: 'folder', folder });
      const lines = !read.ok ? [NOT_CHECKED] : read.outcome.outcome === 'folder' ? read.outcome.notice : [];
      this.notice = { folder, lines };
      if (lines.length > 0) return { ok: false, words: SEND_AGAIN };
    }
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- the time of the send: read once, never changed
    this.sent = { text: prompt, at: new Date() };
    const result = await call(this.#startCall(folder, prompt, attachments));
    if (!result.ok || result.outcome.outcome !== 'started') this.sent = null;
    if (!result.ok) {
      // The files can change before the next send: it reads them again.
      this.notice = null;
      return result;
    }
    if (result.outcome.outcome !== 'started') return { ok: false, words: NOT_STARTED };
    this.linkHandoff?.(result.outcome.thread, prompt);
    started(result.outcome.thread);
    return { ok: true };
  }
}
