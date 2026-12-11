import type { CallResult } from '$lib/agent-threads/live/live.svelte';
import type { Action } from '$lib/agent-threads/live/run';
import type { Profile } from '$lib/agent-threads/live/wire/profiles';
import type { StartAction } from '$lib/agent-threads/live/wire/start';
import { CAN, cannot } from '../composer/draft';
import type { ComposerEngine, Outcome } from '../composer/engine';
import { builtInCommands } from '../composer/mentions/lists/commands';
import type { MentionSources } from '../composer/mentions/sources';
import { chosen, draftCatalogue, FIRST_CHOICE, type DraftChoice, type DraftModels } from './choice';

/** What a folder's own project files make the program do with no question (THR-046), as read for that folder. */
export interface FolderNotice {
  readonly folder: string;
  readonly lines: readonly string[];
  readonly repositories?: readonly string[];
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
  repositories = $state.raw<readonly string[]>([]);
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
    this.repositories = this.repositories.filter((repository) => repository !== folder);
  }

  /** The draft starts with no project, in a scratch folder the runner makes. */
  /** The "Add project" palette is open over the draft. */
  adding = $state(false);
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
    this.repositories = [];
  }

  chooseRepository(repository: string, selected: boolean): void {
    const others = this.repositories.filter((path) => path !== repository);
    this.repositories = selected && repository !== this.folder ? [...others, repository] : others;
  }

  /** The composer's engine for this draft: `call` is the runner, `started` takes the new thread, `retry` asks for the models again. */
  engine(call: (action: Action) => Promise<CallResult>, started: (thread: string) => void, models: DraftModels, retry?: () => void): ComposerEngine {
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
      ...draftCatalogue(this.choice, models),
      ...(retry === undefined ? {} : { askModels: retry }),
      choose: (next) => {
        this.choice = chosen(this.choice, next);
        return Promise.resolve({ ok: true });
      },
      sources: SOURCES,
    };
  }

  /** The runner's start of this draft in `folder` with `prompt`, from the choices that the person made. */
  #startCall(folder: string, prompt: string): StartAction {
    const { program, model, effort, mode, speed } = this.choice;
    // Only a choice of this program is sent: a start that names none uses the runner's default (R-784).
    const profile = this.account?.program === program ? this.account.handle : undefined;
    return { call: 'start', program, folder, mode, model, effort, prompt, ...(speed === undefined ? {} : { speed }), ...(profile === undefined ? {} : { profile }) };
  }

  /**
   * Starts the thread. The folder is read first: when its files run something by themselves the notice is shown and
   * the next send starts (OD-THR21: project settings are honoured, with a notice).
   */
  async #start(prompt: string, call: (action: Action) => Promise<CallResult>, started: (thread: string) => void): Promise<Outcome> {
    const folder = this.scratch ? '' : this.folder;
    if (folder === null) return { ok: false, words: NO_FOLDER };
    const repositories = this.repositories;
    const { program } = this.choice;
    if (repositories.length > 0 && program !== 'codex') return { ok: false, words: 'Choose Codex to start with additional repositories.' };
    const blocker = await this.#noticeBeforeStart(folder, repositories, program, call);
    if (blocker !== undefined) return { ok: false, words: blocker };
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- the time of the send: read once, never changed
    this.sent = { text: prompt, at: new Date() };
    const start = this.#startCall(folder, prompt);
    const result = await call(repositories.length === 0 ? start : { call: 'start_workspace', start: { ...start, worktree: true }, repositories });
    if (!result.ok || result.outcome.outcome !== 'started') this.sent = null;
    if (!result.ok) {
      // The files can change before the next send: it reads them again.
      this.notice = null;
      return result;
    }
    if (result.outcome.outcome !== 'started') return { ok: false, words: NOT_STARTED };
    started(result.outcome.thread);
    return { ok: true };
  }

  async #noticeBeforeStart(folder: string, repositories: readonly string[], program: StartAction['program'], call: (action: Action) => Promise<CallResult>): Promise<string | undefined> {
    if (folder === '' || (this.notice?.folder === folder && JSON.stringify(this.notice.repositories ?? []) === JSON.stringify(repositories))) return undefined;
    const notice = await readWorkspaceNotice(folder, repositories, call);
    if (this.folder !== folder || this.repositories !== repositories || this.choice.program !== program) return 'The workspace choice changed. Send again to use the current selection.';
    this.notice = notice;
    if (notice.lines.length === 0) return undefined;
    return repositories.length === 0 ? SEND_AGAIN : 'Review what the selected repositories can run. Send again to start this workspace.';
  }

}

async function readWorkspaceNotice(folder: string, repositories: readonly string[], call: (action: Action) => Promise<CallResult>): Promise<FolderNotice> {
  const notices = await Promise.all([folder, ...repositories].map(async (path) => {
    const answer = await call({ call: 'folder', folder: path });
    const lines = answer.ok && answer.outcome.outcome === 'folder' ? answer.outcome.notice : [NOT_CHECKED];
    return lines.length === 0 || repositories.length === 0 ? lines : [path, ...lines];
  }));
  return { folder, lines: notices.flat(), ...(repositories.length === 0 ? {} : { repositories }) };
}
