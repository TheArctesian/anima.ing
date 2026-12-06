export const TERMINAL_WRITE_LIMIT = 4096;
const TERMINAL_CHUNK_LIMIT = 16_384;
const TERMINAL_DIMENSION_LIMIT = 500;

export interface TerminalSize {
  readonly rows: number;
  readonly cols: number;
}

type TerminalCommand =
  | ({ readonly kind: 'open' | 'resize' } & TerminalSize)
  | { readonly kind: 'read'; readonly after: number }
  | { readonly kind: 'write'; readonly bytes: readonly number[] }
  | { readonly kind: 'close' };

export type DefaultTerminalRequest = TerminalCommand & { readonly thread: string };

type NamedCommand =
  | { readonly kind: 'list_sessions' }
  | { readonly kind: 'session'; readonly session: string; readonly command: TerminalCommand };

export type TerminalRequest = (
  | TerminalCommand
  | NamedCommand
  | { readonly kind: 'repository'; readonly repository: string; readonly terminal: NamedCommand }
) & { readonly thread: string };

export interface TerminalAction {
  readonly call: 'local_terminal';
  readonly terminal: TerminalRequest;
}

export interface TerminalChunk {
  readonly kind: 'chunk';
  readonly bytes: Uint8Array;
  readonly next: number;
  readonly skipped: boolean;
  readonly ended: boolean;
}

export type TerminalReply =
  | { readonly kind: 'ready' }
  | { readonly kind: 'sessions'; readonly sessions: readonly string[] }
  | TerminalChunk
  | { readonly kind: 'refused'; readonly words: string; readonly delivery?: 'unknown' | undefined };

export interface TerminalOutcome {
  readonly outcome: 'local_terminal';
  readonly terminal: TerminalReply;
}

function byteValues(value: unknown): Uint8Array | null {
  if (!Array.isArray(value) || value.length > TERMINAL_CHUNK_LIMIT) return null;
  for (const byte of value as unknown[]) {
    if (typeof byte !== 'number' || !Number.isInteger(byte) || byte < 0 || byte > 255) return null;
  }
  return Uint8Array.from(value as number[]);
}

function chunkFrom(value: Record<string, unknown>): TerminalChunk | null {
  const { next, skipped, ended } = value;
  if (typeof next !== 'number' || !Number.isSafeInteger(next) || next < 0 || typeof skipped !== 'boolean' || typeof ended !== 'boolean') return null;
  const bytes = byteValues(value.bytes);
  return bytes === null ? null : { kind: 'chunk', bytes, next, skipped, ended };
}

function sessionsFrom(value: unknown): TerminalReply | null {
  if (!Array.isArray(value) || value.length > 4) return null;
  const ids = value as unknown[];
  if (!ids.every((id): id is string => typeof id === 'string' && /^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/u.test(id) && id !== '00000000-0000-0000-0000-000000000000')) return null;
  return new Set(ids).size === ids.length ? { kind: 'sessions', sessions: ids } : null;
}

function replyFrom(value: unknown): TerminalReply | null {
  if (value === null || typeof value !== 'object' || Array.isArray(value)) return null;
  const record = value as Record<string, unknown>;
  switch (record.kind) {
    case 'ready':
      return { kind: 'ready' };
    case 'sessions':
      return sessionsFrom(record.sessions);
    case 'refused':
      return typeof record.words === 'string' && record.words.trim() !== '' ? { kind: 'refused', words: record.words.slice(0, 512) } : null;
    case 'chunk':
      return chunkFrom(record);
    default:
      return null;
  }
}

export function terminalFrom(value: unknown): TerminalOutcome | null {
  const terminal = replyFrom(value);
  return terminal === null ? null : { outcome: 'local_terminal', terminal };
}

export function terminalSize(size: TerminalSize): TerminalSize {
  const bounded = (n: number): number => Number.isFinite(n) ? Math.max(1, Math.min(TERMINAL_DIMENSION_LIMIT, Math.trunc(n))) : 1;
  return { rows: bounded(size.rows), cols: bounded(size.cols) };
}
