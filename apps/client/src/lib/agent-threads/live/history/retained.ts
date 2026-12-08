import { entryFrom, type Entry } from '../../thread';

export interface RetainedTurn {
  readonly sourceTurn: string;
  readonly entries: readonly Entry[];
}

export type RetainedProvider = 'codex' | 'claude_code';

export interface RetainedSession {
  readonly turns: readonly RetainedTurn[];
  readonly limited: boolean;
}

function record(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function turnFrom(value: unknown): RetainedTurn | null {
  if (!record(value) || typeof value.sourceTurn !== 'string' || !/^[a-zA-Z0-9_-]{1,128}$/.test(value.sourceTurn)
    || !Array.isArray(value.entries)) return null;
  const entries = value.entries.map(entryFrom);
  return entries.every((entry): entry is Entry => entry !== null) && entries.at(-1)?.kind === 'turn_end'
    ? { sourceTurn: value.sourceTurn, entries }
    : null;
}

export function retainedSessionFrom(provider: RetainedProvider, session: string, value: unknown): RetainedSession | null {
  const format = provider === 'codex' ? 'codex_retained' : 'claude_retained';
  if (!record(value) || value.format !== format || value.session !== session
    || typeof value.limited !== 'boolean' || !Array.isArray(value.turns)) return null;
  const turns = value.turns.map(turnFrom);
  if (!turns.every((turn): turn is RetainedTurn => turn !== null)) return null;
  if (new Set(turns.map((turn) => turn.sourceTurn)).size !== turns.length) return null;
  return { turns, limited: value.limited };
}
