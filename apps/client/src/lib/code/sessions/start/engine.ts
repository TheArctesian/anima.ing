/**
 * The composer of a new session that the hub places (THR-293): the normal composer of a new thread, whose send starts
 * the session through `startAgentSession` in place of the runner of this computer. Its program picker offers Claude
 * Code and Codex with their default models, as the hub starts each program with its own default.
 */
import { cannot, CAN } from '../../composer/draft';
import type { ComposerEngine, Outcome } from '../../composer/engine';
import { builtInCommands } from '../../composer/mentions/lists/commands';
import type { MentionSources } from '../../composer/mentions/sources';
import { chosen, draftCatalogue, type DraftChoice } from '../../draft/choice';

const NO_FILES = 'Files can be attached after the session has started.';
const NO_QUEUE = 'The session has not started: nothing is running for a message to wait for.';
const NO_SEARCH = 'The repository is searched after the session has started.';
const NO_DICTATE = 'Voice input is not built yet.';
const NO_COMMAND = 'The hub has no such command for a new session.';
const DEFAULT_ONLY = 'A session on another machine starts with the default model of its program.';
const LAUNCHED = new Set(['claude_code', 'codex']);

const SOURCES: MentionSources = {
  commands: builtInCommands({ model: CAN, clear: cannot(NO_COMMAND) }),
  skills: [],
  files: () => Promise.resolve([]),
  search: cannot(NO_SEARCH),
};

const refused = (words: string) => (): Promise<Outcome> => Promise.resolve({ ok: false, words });

/** The catalogue of the draft's picker for a start through the hub: the two programs that it starts, each with its default model only. */
export function startCatalogue(choice: DraftChoice): Pick<ComposerEngine, 'catalogue' | 'choice'> {
  const { catalogue, choice: shown } = draftCatalogue(choice, { state: 'listed', lists: {} });
  return {
    catalogue: {
      providers: catalogue.providers.filter((provider) => LAUNCHED.has(provider.id)).map(({ id, name, icon, can }) => ({ id, name, icon, can })),
      models: catalogue.models.filter((model) => LAUNCHED.has(model.provider)),
      modes: catalogue.modes,
      notice: { words: DEFAULT_ONLY, failed: false },
    },
    choice: shown,
  };
}

/** `send` starts the session with the prompt; `onChoice` takes the program that the person picked. */
export function startEngine(choice: DraftChoice, onChoice: (next: DraftChoice) => void, send: (prompt: string) => Promise<Outcome>): ComposerEngine {
  return {
    phase: 'idle',
    ended: null,
    send: (message) => (message.attachments.length > 0 ? Promise.resolve({ ok: false, words: NO_FILES }) : send(message.prompt)),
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
    ...startCatalogue(choice),
    choose: (next) => {
      onChoice(chosen(choice, next));
      return Promise.resolve({ ok: true });
    },
    sources: SOURCES,
  };
}
