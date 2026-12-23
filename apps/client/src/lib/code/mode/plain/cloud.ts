/** A model that answers outside the machines of the person, through a sign-in of their own (CHAT-039). */
export interface CloudModel {
  readonly name: string;
  /** Who gets the messages. */
  readonly provider: string;
  readonly plan: string;
}

const CLAUDE = '@claude/';

/** What `id` says of itself, so that a saved reply keeps its name when the sign-in is gone; undefined for a local model. */
export function cloudModel(id: string): CloudModel | undefined {
  if (!id.startsWith(CLAUDE)) return undefined;
  const family = id.slice(CLAUDE.length);
  return { name: 'Claude ' + family.charAt(0).toUpperCase() + family.slice(1), provider: 'Anthropic', plan: 'Claude' };
}

export function modelName(id: string): string {
  return cloudModel(id)?.name ?? id;
}

export const cloudLabel = (model: CloudModel): string => 'Cloud · ' + model.provider;
