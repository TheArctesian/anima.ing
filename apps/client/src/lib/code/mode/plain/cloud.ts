/** A model that answers outside the machines of the person, through a sign-in of their own (CHAT-039). */
export interface CloudModel {
  readonly name: string;
  /** Who gets the messages. */
  readonly provider: string;
  readonly icon: 'claude' | 'openai';
  readonly plan: string;
  /** What must be signed in on this computer. */
  readonly program: string;
  /** What the program adds to a message by itself. */
  readonly adds?: string;
}

const CLAUDE = '@claude/';
const CHATGPT = '@chatgpt/';

const capital = (word: string): string => word.charAt(0).toUpperCase() + word.slice(1);

/** `gpt-6.1-terra` is GPT-6.1 Terra. */
function gptName(slug: string): string {
  const [family = '', version = '', ...rest] = slug.split('-');
  return family === 'gpt' ? [`GPT-${capital(version)}`, ...rest.map(capital)].join(' ') : slug;
}

/** What `id` says of itself, so that a saved reply keeps its name when the sign-in is gone; undefined for a local model. */
export function cloudModel(id: string): CloudModel | undefined {
  if (id.startsWith(CLAUDE)) {
    return { name: 'Claude ' + capital(id.slice(CLAUDE.length)), provider: 'Anthropic', icon: 'claude', plan: 'Claude', program: 'Claude Code' };
  }
  if (!id.startsWith(CHATGPT)) return undefined;
  return {
    name: gptName(id.slice(CHATGPT.length)), provider: 'OpenAI', icon: 'openai', plan: 'ChatGPT', program: 'Codex',
    adds: 'Codex also sends your own AGENTS.md of its folder, if you have one.',
  };
}

export function modelName(id: string): string {
  return cloudModel(id)?.name ?? id;
}

export const cloudLabel = (model: CloudModel): string => 'Cloud · ' + model.provider;
