import type { CallResult } from '$lib/agent-threads/live/live.svelte';
import type { Action, StartAction } from '$lib/agent-threads/live/run';
import { dictationCapability } from '../composer/voice/native';
import { CAN, cannot } from '../composer/draft';
import type { ComposerEngine, Outcome } from '../composer/engine';
import { builtInCommands } from '../composer/mentions/lists/commands';
import type { CommandSearch, MentionSources } from '../composer/mentions/sources';
import { chosen, draftCatalogue, FIRST_CHOICE, type DraftChoice, type DraftModels } from './choice';
import { fitsHandoff, HANDOFF_MODE, NO_SCOPE, TARGET, UNCONFIRMED, type LocalHandoff } from '../chat/handoff/local';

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
const NO_COMMAND = 'The runner has no such command yet.';

const COMMAND_UNAVAILABLE = 'This Claude command is unavailable in the selected project. Open the command menu to select it again, or edit the draft.';

type CommandSources = Pick<MentionSources, 'onCommands' | 'onProviderCommand'>;

interface DraftLookups {
  readonly retry?: () => void;
  readonly commands?: CommandSources | undefined;
}

interface SelectedClaudeCommand {
  readonly folder: string;
  readonly name: string;
}

interface PreparedStart {
  readonly prompt: string;
  readonly action: Action;
  readonly command: SelectedClaudeCommand | null;
}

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
  #command: SelectedClaudeCommand | null = null;
  repositories = $state.raw<readonly string[]>([]);
  /** The notice of the last folder that was read, shown over the composer until the start. */
  notice = $state<FolderNotice | null>(null);

  handoffUncertain = $state(false);

  constructor(folder: string | null, readonly handoff?: HandoffDraft) {
    this.folder = handoff?.selection.worktree ?? folder;
    this.scratch = this.folder === null;
    if (handoff !== undefined) this.choice = { program: TARGET, mode: HANDOFF_MODE, model: null, effort: null };
  }

  /** The draft starts in `folder`, a project of this computer. */
  inFolder(folder: string): void {
    if (this.handoff !== undefined) return;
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
    if (this.handoff === undefined) this.adding = true;
    return this;
  }

  withoutProject(): void {
    if (this.handoff !== undefined) return;
    this.folder = null;
    this.scratch = true;
    this.repositories = [];
  }

  chooseRepository(repository: string, selected: boolean): void {
    if (this.handoff !== undefined) return;
    const others = this.repositories.filter((path) => path !== repository);
    this.repositories = selected && repository !== this.folder ? [...others, repository] : others;
  }

  selectClaudeCommand(folder: string, name: string): void {
    this.#command = { folder, name };
  }

  #commandFits(command: SelectedClaudeCommand): boolean {
    return this.handoff === undefined && this.#command === command && !this.scratch && this.folder === command.folder && this.choice.program === 'claude_code';
  }

  async #checkCommand(command: SelectedClaudeCommand, search?: CommandSearch): Promise<boolean> {
    if (!this.#commandFits(command) || search === undefined) return false;
    const listed = await search().catch(() => null);
    return this.#commandFits(command) && listed !== null && !listed.pending && listed.commands.some((row) => row.name === command.name);
  }

  /** The composer's engine for this draft: `call` is the runner, `started` takes the new thread, `retry` asks for the models again. */
  engine(call: (action: Action) => Promise<CallResult>, started: (thread: string) => void, models: DraftModels, { retry, commands }: DraftLookups = {}): ComposerEngine {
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
      send: async (message) => (message.attachments.length > 0 ? { ok: false, words: NO_FILES } : this.#start(message.prompt, call, started, commands?.onCommands)),
      interrupt: () => Promise.resolve({ ok: true }),
      attach: cannot(NO_FILES),
      dictate: dictationCapability(),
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
      sources: commands === undefined ? SOURCES : { ...SOURCES, ...commands },
    };
  }

  async #start(prompt: string, call: (action: Action) => Promise<CallResult>, started: (thread: string) => void, search?: CommandSearch): Promise<Outcome> {
    const token = prompt.split(/\s/u, 1)[0];
    if (this.#command !== null && token !== '/' + this.#command.name) this.#command = null;
    const command = this.#command;
    if (command !== null && !(await this.#checkCommand(command, search))) {
      return { ok: false, words: COMMAND_UNAVAILABLE };
    }
    return this.#startPrepared(prompt, call, started, command);
  }

  async #startPrepared(prompt: string, call: (action: Action) => Promise<CallResult>, started: (thread: string) => void, command: SelectedClaudeCommand | null): Promise<Outcome> {
    if (this.handoffUncertain) return { ok: false, words: UNCONFIRMED };
    const handoff = this.handoff;
    if (handoff !== undefined && !fitsHandoff(prompt)) return { ok: false, words: 'Shorten the handoff draft before sending.' };
    const folder = handoff?.selection.worktree ?? (this.scratch ? '' : this.folder);
    if (folder === null) return { ok: false, words: NO_FOLDER };
    const choice: DraftChoice = handoff === undefined ? this.choice : { ...this.choice, program: TARGET, mode: HANDOFF_MODE };
    const repositories = handoff === undefined ? this.repositories : [];
    if (repositories.length > 0 && choice.program !== 'codex') return { ok: false, words: 'Choose Codex to start with additional repositories.' };
    const blocker = await this.#noticeBeforeStart(folder, repositories, choice.program, call);
    if (blocker !== undefined) return { ok: false, words: blocker };
    return this.#sendStart({ prompt, action: startAction(folder, prompt, choice, repositories), command }, call, started);
  }

  async #sendStart({ prompt, action, command }: PreparedStart, call: (action: Action) => Promise<CallResult>, started: (thread: string) => void): Promise<Outcome> {
    const handoff = this.handoff;
    if (handoff !== undefined && !await handoff.verify()) return { ok: false, words: NO_SCOPE };
    if (command !== null && !this.#commandFits(command)) return { ok: false, words: COMMAND_UNAVAILABLE };
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- the time of the send: read once, never changed
    this.sent = { text: prompt, at: new Date() };
    const result = await call(action);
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

  async #noticeBeforeStart(folder: string, repositories: readonly string[], program: StartAction['program'], call: (action: Action) => Promise<CallResult>): Promise<string | undefined> {
    if (folder === '' || (this.notice?.folder === folder && JSON.stringify(this.notice.repositories ?? []) === JSON.stringify(repositories))) return undefined;
    const notice = await readWorkspaceNotice(folder, repositories, call);
    if (this.folder !== folder || (this.handoff === undefined && this.repositories !== repositories) || this.choice.program !== program) return 'The workspace choice changed. Send again to use the current selection.';
    this.notice = notice;
    if (notice.lines.length === 0) return undefined;
    return repositories.length === 0 ? SEND_AGAIN : 'Review what the selected repositories can run. Send again to start this workspace.';
  }

}

function startAction(folder: string, prompt: string, choice: DraftChoice, repositories: readonly string[]): Action {
  const { program, model, effort, mode, speed } = choice;
  const start: StartAction = { call: 'start', program, folder, mode, model, effort, prompt, ...(speed === undefined ? {} : { speed }) };
  return repositories.length === 0 ? start : { call: 'start_workspace', start: { ...start, worktree: true }, repositories };
}

async function readWorkspaceNotice(folder: string, repositories: readonly string[], call: (action: Action) => Promise<CallResult>): Promise<FolderNotice> {
  const notices = await Promise.all([folder, ...repositories].map(async (path) => {
    const answer = await call({ call: 'folder', folder: path });
    const lines = answer.ok && answer.outcome.outcome === 'folder' ? answer.outcome.notice : [NOT_CHECKED];
    return lines.length === 0 || repositories.length === 0 ? lines : [path, ...lines];
  }));
  return { folder, lines: notices.flat(), ...(repositories.length === 0 ? {} : { repositories }) };
}
