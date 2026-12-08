/** Each fact of a row crosses a process boundary, so each field is checked; a part that does not read is absent (TH112). */

export type WorkspaceKind = 'checkout' | 'worktree' | 'folder';

export interface RunWorkspace {
  readonly kind: WorkspaceKind;
  /** The folder of the thread when there is no Git. */
  readonly top: string;
  /** Read again at the end of each turn; `null` on a detached `HEAD` or with no Git. */
  readonly branch: string | null;
}

/**
 * `context` is what the next request sends and `window` the model's context size. Codex counts `input` and `output`
 * for the whole thread, Claude Code for the last turn; only Claude Code says a cost.
 */
export interface RunUsage {
  readonly context: number | null;
  readonly window: number | null;
  readonly input: number;
  readonly output: number;
  readonly costUsd: number | null;
  readonly sessionTotal?: true;
}

const KINDS: readonly string[] = ['checkout', 'worktree', 'folder'];

function isRecord(value: unknown): value is Readonly<Record<string, unknown>> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function count(value: unknown): number | null {
  return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0 ? value : null;
}

export function workspaceFrom(value: unknown): RunWorkspace | null {
  if (!isRecord(value) || typeof value.kind !== 'string' || !KINDS.includes(value.kind) || typeof value.top !== 'string') return null;
  const branch = typeof value.branch === 'string' && value.branch !== '' ? value.branch : null;
  return { kind: value.kind as WorkspaceKind, top: value.top, branch };
}

export function usageFrom(value: unknown): RunUsage | null {
  if (!isRecord(value)) return null;
  const input = count(value.input);
  const output = count(value.output);
  if (input === null || output === null) return null;
  const cost = typeof value.cost_usd === 'number' && Number.isFinite(value.cost_usd) ? value.cost_usd : null;
  return { context: count(value.context), window: count(value.window), input, output, costUsd: cost, ...(value.session_total === true ? { sessionTotal: true as const } : {}) };
}

/** The native runner’s durable link to the precise source of a child thread. */
export interface RunLineage {
  readonly parent: string;
  readonly sourceTurn: string;
}

export function isRunnerId(value: unknown): value is string {
  return typeof value === 'string' && /^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/u.test(value) && value !== '00000000-0000-0000-0000-000000000000';
}

export function lineageFrom(value: unknown, id: string): RunLineage | null {
  if (typeof value !== 'object' || value === null || !('parent' in value) || !('source_turn' in value)) return null;
  const { parent, source_turn: sourceTurn } = value;
  if (!isRunnerId(parent) || parent === id) return null;
  return typeof sourceTurn === 'string' && sourceTurn.trim() !== '' ? { parent, sourceTurn } : null;
}

/** What the runner says that the client may offer for a row; a child never previews files or opens a terminal. */
export interface RunCapabilities {
  readonly previewFiles?: true;
  readonly sideChatCapable?: boolean;
  readonly localTerminalCapable?: boolean;
}

export function capabilitiesFrom(value: Readonly<Record<string, unknown>>, root: boolean): RunCapabilities {
  return {
    ...(root && value.preview_files === true ? { previewFiles: true as const } : {}),
    sideChatCapable: value.side_chat_capable === true,
    localTerminalCapable: root && value.local_terminal_capable === true,
  };
}

/** The parent that delegated a root thread, or whether the thread may delegate a child. */
export interface RunDelegation {
  readonly delegatedFrom?: string;
  readonly canDelegate?: true;
}

export function delegationFrom(value: Readonly<Record<string, unknown>>, id: string, lineage: RunLineage | null): RunDelegation {
  if (lineage !== null) return {};
  if (isRunnerId(value.delegated_from) && value.delegated_from !== id) {
    return { delegatedFrom: value.delegated_from };
  }
  return value.can_delegate === true ? { canDelegate: true } : {};
}
