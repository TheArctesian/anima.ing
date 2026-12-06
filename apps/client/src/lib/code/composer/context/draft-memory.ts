import { boundedExcerpt, contextFits, type ContextCard, type DraftContext } from './context';
import type { Message } from '../engine';

type RememberedDraft = Message & { readonly deliveryProblem: string | null };
type Quote = Extract<DraftContext, { readonly kind: 'quoted-turn' }>;

/** Drafts outlive their composers in this window. An opened composer reads its draft once. */
// eslint-disable-next-line svelte/prefer-svelte-reactivity -- the composer keeps the live draft and projects it into this map
export const draftMemory = new Map<string, RememberedDraft>();

let nextCard = 0;

export function contextCard(source: DraftContext): ContextCard {
  return { id: ++nextCard, source };
}

export function addStoredQuote(thread: string, quote: Quote): 'added' | 'already' | 'full' {
  const current: RememberedDraft = draftMemory.get(thread) ?? { prompt: '', attachments: [], deliveryProblem: null };
  const kept = current.context ?? [];
  if (kept.some(({ source }) => source.kind === 'quoted-turn'
    && source.sourceThread === quote.sourceThread && source.replyId === quote.replyId)) return 'already';
  const context = [...kept, contextCard(quote)];
  if (!boundedExcerpt(quote.text) || !contextFits(current.prompt, context)) return 'full';
  draftMemory.set(thread, { ...current, context });
  return 'added';
}
