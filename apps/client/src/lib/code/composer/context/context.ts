import type { Scope as ChangesScope } from '$lib/agent-threads/workspace/changes';
import { LIMITS } from '../attachments/attach';

interface Excerpt {
  readonly sourceThread: string;
  readonly text: string;
}

interface WorkspaceExcerpt extends Excerpt {
  readonly worktree?: string | undefined;
}

export type DraftContext =
  | (Excerpt & { readonly kind: 'codex-skill'; readonly name: string; readonly path: string; readonly scope: string })
  | (WorkspaceExcerpt & { readonly kind: 'file-lines'; readonly path: string; readonly first: number; readonly last: number })
  | (WorkspaceExcerpt & ChangesScope & { readonly kind: 'diff-hunk'; readonly path: string; readonly hunk: string })
  | (WorkspaceExcerpt & { readonly kind: 'terminal-excerpt'; readonly terminal: string })
  | (Excerpt & { readonly kind: 'reply'; readonly replyId: string })
  | (Excerpt & { readonly kind: 'quoted-turn'; readonly replyId: string; readonly sourceTitle: string });

export interface ContextCard {
  readonly id: number;
  readonly source: DraftContext;
}

export type AddDraftContext = (targetThread: string, context: DraftContext) => boolean;

export const MAX_EXCERPT = 4_000;
export const MAX_CONTEXT_CARDS = 8;

export function contextLabel(source: DraftContext): string {
  switch (source.kind) {
    case 'codex-skill':
      return `Skill · ${source.name}`;
    case 'file-lines': {
      const range = source.first === source.last ? String(source.first) : `${String(source.first)}–${String(source.last)}`;
      return `${source.path}:${range}`;
    }
    case 'diff-hunk':
      return `Diff hunk · ${source.path}`;
    case 'terminal-excerpt':
      return source.terminal === source.sourceThread ? 'Terminal excerpt' : `Terminal ${source.terminal.slice(-8)} excerpt`;
    case 'reply':
      return 'Reply excerpt';
    case 'quoted-turn':
      return `Quoted reply · ${source.sourceTitle}`;
  }
}

export function diffScopeLabel(scope: ChangesScope): string {
  if (scope.scope === 'turn') return `Turn ${String(scope.turn)}`;
  return scope.scope === 'uncommitted' ? 'Uncommitted' : 'This thread';
}

function promptScope(scope: ChangesScope): string {
  if (scope.scope === 'turn') return `turn ${String(scope.turn)}`;
  return scope.scope;
}

function formatCard({ source }: ContextCard): string {
  const meta = source.kind === 'diff-hunk' ? ` (${promptScope(source)})` : '';
  const language = source.kind === 'diff-hunk' ? 'diff' : 'text';
  const fence = '`'.repeat(Math.max(2, ...Array.from(source.text.matchAll(/`+/g), ([run]) => run.length)) + 1);
  return `${JSON.stringify(contextLabel(source))}${meta}\n${fence}${language}\n${source.text}\n${fence}`;
}

export function promptWithContext(prompt: string, cards: readonly ContextCard[]): string {
  return cards.length === 0 ? prompt : [prompt, ...cards.filter(({ source }) => source.kind !== 'codex-skill').map(formatCard)].filter((part) => part !== '').join('\n\n');
}

export function contextFits(prompt: string, cards: readonly ContextCard[]): boolean {
  return cards.length <= MAX_CONTEXT_CARDS && promptWithContext(prompt, cards).length <= LIMITS.promptChars;
}

export function contextSendBlock(prompt: string, cards: readonly ContextCard[], followUp: boolean): string | null {
  if (followUp && cards.some(({ source }) => source.kind === 'codex-skill')) return 'Send skills directly when the thread is idle.';
  return cards.length > 0 && !contextFits(prompt, cards) ? 'Remove some context or shorten your message.' : null;
}

export function boundedExcerpt(text: string): boolean {
  return text.length <= MAX_EXCERPT && text.trim() !== '';
}
