import type { BrowserContext } from '@playwright/test';
import { BEARER_TOKEN, HUB_ORIGIN } from '../../synthetic/access';

/** A stand-in desktop shell for the Threads shots (THR-011); it reaches no runner, session file or key store of this computer. */

/** A string `@<minutes>` is a time that many minutes from the shot (`@-10`, `@-0.7`); other strings that start with `@` stay text. */
export interface Scenario {
  readonly rows: readonly Record<string, unknown>[];
  readonly threads: Readonly<Record<string, Record<string, unknown>>>;
  readonly running: readonly Record<string, unknown>[];
  /** Words while the holder of the programs is older than the daemon (TH98). */
  readonly holder?: string;
  /** How the person lists each thread (TH46). */
  readonly listings: readonly Record<string, unknown>[];
  readonly updates: readonly Record<string, unknown>[];
  readonly runnerDown?: true;
  readonly plainChat?: { /** Milliseconds between the words of a reply; all at once when left out. */ readonly pace?: number; /** The cloud models of the sign-ins of this computer. */ readonly cloud?: readonly string[]; readonly responsesOnly?: boolean; readonly metadata?: Record<string, unknown>; readonly model: string; readonly prompt: string; readonly reply: string; readonly followup?: { readonly prompt: string; readonly reply: string } };
  /** What the project files of each folder run by themselves (THR-046), by folder. */
  readonly notices?: Readonly<Record<string, readonly string[]>>;
  readonly startAnswer?: Record<string, unknown>;
  /** The models each program lists, as the call `models` answers (TH104); none when left out. */
  readonly models?: readonly Record<string, unknown>[];
  readonly modelsSaid?: string;
  /** The folders in each folder, as the call `folders` answers (TH113); a folder left out is refused. */
  readonly disk?: Readonly<Record<string, readonly string[]>>;
  /** The whole answer of a call, by its name. */
  readonly answers?: Readonly<Record<string, unknown>>;
  readonly files?: readonly { readonly path: string; readonly folder: boolean }[];
}

/** What the first init script leaves on the window for the second. */
interface ChatInvocation {
  readonly origin: string;
  readonly input?: { readonly origin: string; readonly model: string; readonly messages: readonly { role: string; content: string }[] };
  readonly onEvent?: { readonly id: number };
  readonly handlers: ReadonlyMap<number, (message: unknown) => void>;
}

interface Gallery {
  readonly listeners: Map<string, number>;
  readonly world: Scenario;
  readonly runner: (action: Record<string, unknown>) => unknown;
}

/** Runs in the page. */
function seedRunner(made: Scenario): void {
  const now = Date.now();
  const timed = (value: unknown): unknown => {
    if (typeof value === 'string' && /^@-?[0-9]+(?:\.[0-9]+)?$/.test(value)) return new Date(now + Number(value.slice(1)) * 60_000).toISOString();
    if (Array.isArray(value)) return value.map(timed);
    if (typeof value === 'object' && value !== null) return Object.fromEntries(Object.entries(value).map(([key, each]) => [key, timed(each)]));
    return value;
  };
  const world = timed(made) as Scenario;
  const offers = (model: string): boolean => [world.plainChat?.model, world.plainChat?.cloud].flat().includes(model);
  /** Says the reply, word by word when there is a pace, and returns the time that it takes. */
  const speak = (reply: string, emit: (message: unknown) => void, pace?: number): number => {
    const parts = pace === undefined ? [reply] : reply.split(/(?<= )/);
    const later = (work: () => void, turn: number): void => { if (pace === undefined) work(); else setTimeout(work, pace * turn); };
    parts.forEach((text, index) => { later(() => { emit({ index, message: { text } }); }, index + 1); });
    later(() => { emit({ index: parts.length, end: true }); }, parts.length + 1);
    return (pace ?? 0) * (parts.length + 1);
  };
  const answers: Record<string, (action: Record<string, unknown>) => unknown> = {
    list: () => (world.holder === undefined ? { outcome: 'threads', threads: world.running } : { outcome: 'threads', threads: world.running, holder: world.holder }),
    listings: () => ({ outcome: 'listings', listings: world.listings }),
    change_listing: () => ({ outcome: 'listings', listings: world.listings }),
    folder: (action) => ({ outcome: 'folder', notice: world.notices?.[String(action['folder'])] ?? [] }),
    models: () =>
      world.modelsSaid === undefined ? { outcome: 'models', models: world.models ?? [] } : { outcome: 'refused', refusal: 'program_does_not_answer', said: world.modelsSaid },
    projects: () => ({ outcome: 'projects', projects: [] }),
    files: (action) => ({ outcome: 'files', paths: world.files?.filter((file) => file.path.includes(String(action['query']))) ?? [], more: false }),
    folders: (action) => {
      const folder = String(action['folder']);
      const names = world.disk?.[folder];
      return names === undefined ? { outcome: 'refused', refusal: 'folder_not_permitted' } : { outcome: 'folders', folder, folders: names, more: false };
    },
    model_chat: (action) => {
      const { origin, input, onEvent, handlers } = action as unknown as ChatInvocation;
      const fixture = world.plainChat;
      const emit = onEvent === undefined ? undefined : handlers.get(onEvent.id);
      if (fixture === undefined || input?.origin !== origin || !offers(input.model) || emit === undefined) return false;
      const same = (wanted: { role: string; content: string | undefined }, message: (typeof input.messages)[number] | undefined): boolean =>
        message?.role === wanted.role && (message.content === wanted.content
          || (message.role === 'user' && message.content.startsWith('Answer in Markdown.') && message.content.endsWith('User request:\n' + wanted.content)));
      const followup = fixture.followup;
      const expected = [
        { role: 'user', content: fixture.prompt }, { role: 'assistant', content: fixture.reply }, { role: 'user', content: followup?.prompt },
      ];
      const exact = input.messages.length === expected.length && expected.every((wanted, index) => same(wanted, input.messages[index]));
      const response = followup !== undefined && exact ? followup.reply
        : same({ role: 'user', content: fixture.prompt }, input.messages.at(-1)) && (followup === undefined || input.messages.length === 1)
          ? fixture.reply : undefined;
      if (response === undefined) return false;
      return speak(response, emit, fixture.pace);
    },
    start: () => world.startAnswer ?? { outcome: 'started', thread: String(world.running[0]?.['id'] ?? '') },
  };
  const listeners = new Map<string, number>();
  Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', {
    unregisterListener: (event: string, id: number) => listeners.get(event) === id && listeners.delete(event),
  });
  const gallery: Gallery = { world, listeners, runner: (action) => world.answers?.[String(action['call'])] ?? answers[String(action['call'])]?.(action) ?? { outcome: 'ok' } };
  Reflect.set(window, '__gallery', gallery);
}

/** Runs in the page. */
function standIn({ origin, token }: { origin: string; token: string }): void {
  const { world, runner, listeners } = Reflect.get(window, '__gallery') as Gallery;
  const handlers = new Map<number, (message: unknown) => void>();
  let next = 1;
  const emit = (event: string, payload: unknown): void => {
    const id = listeners.get(event);
    if (id !== undefined) handlers.get(id)?.({ event, id, payload });
  };
  window.addEventListener('gallery-runner-update', (update) => {
    if (update instanceof CustomEvent) emit('agent-runner:update', update.detail);
  });
  const fail = (code: string): Promise<never> => Promise.reject(Object.assign(new Error(code), { code }));
  const watch = (): Promise<unknown> => {
    if (world.runnerDown === true) return fail('not_running');
    setTimeout(() => {
      emit('agent-runner:link', true);
      for (const update of world.updates) emit('agent-runner:update', update);
    }, 50);
    return Promise.resolve(null);
  };
  const commands: Record<string, (args: Record<string, unknown>) => Promise<unknown>> = {
    access_token_read: () => Promise.resolve(token),
    agent_threads_list: () => Promise.resolve(world.rows),
    agent_thread_read: (args) => {
      const thread = world.threads[String(args['id'])];
      return thread === undefined ? fail('not_found') : Promise.resolve(thread);
    },
    agent_runner_call: (args) => (world.runnerDown === true ? fail('not_running') : Promise.resolve(runner((args['action'] ?? {}) as Record<string, unknown>))),
    agent_runner_watch: watch,

    model_chat_models: (args) => world.plainChat === undefined ? fail('failed') : Promise.resolve(args.checkModel === world.plainChat.model ? { tools: !world.plainChat.responsesOnly || args.codex === true } : { data: [{ ...world.plainChat.metadata, id: world.plainChat.model }] }),
    model_chat_accounts: () => Promise.resolve({ data: (world.plainChat?.cloud ?? []).map((id) => ({ id, context: 200_000, capabilities: ['vision'] })) }),
    model_chat_send: (args) => {
      const takes = runner({ ...args, call: 'model_chat', origin, handlers });
      return typeof takes === 'number' ? new Promise((done) => { setTimeout(() => { done(null); }, takes); }) : fail('failed');
    },

    'plugin:event|listen': (args) => {
      const id = Number(args['handler']);
      listeners.set(String(args['event']), id);
      return Promise.resolve(id);
    },
  };
  const quiet = new Set(['plugin:event|unlisten', 'plugin:updater|check', 'plugin:log|log']);
  localStorage.setItem('anima.hubAddress', origin);
  Reflect.set(window, 'isTauri', true);
  Reflect.set(window, '__TAURI_INTERNALS__', {
    metadata: { currentWindow: { label: 'main' }, currentWebview: { windowLabel: 'main', label: 'main' } },
    transformCallback: (handler: (message: unknown) => void) => {
      const id = next++;
      handlers.set(id, handler);
      return id;
    },
    unregisterCallback: (id: number) => handlers.delete(id),
    convertFileSrc: (path: string) => path,
    invoke: (command: string, args: Record<string, unknown> | undefined) => {
      if (quiet.has(command)) return Promise.resolve(null);
      return commands[command]?.(args ?? {}) ?? fail('failed');
    },
  });
}

export async function installDesktopShell(context: BrowserContext, scenario: Scenario): Promise<void> {
  await context.addInitScript(seedRunner, scenario);
  await context.addInitScript(standIn, { origin: HUB_ORIGIN, token: BEARER_TOKEN });
}
