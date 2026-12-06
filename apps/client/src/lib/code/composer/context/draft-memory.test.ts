import { afterEach, expect, it } from 'vitest';
import { addStoredQuote, draftMemory } from './draft-memory';

afterEach(() => draftMemory.clear());

it('retains the parent text and uncertain delivery notice while adding one copy of a child result', () => {
  draftMemory.set('parent', { prompt: 'Unsent parent text.', attachments: [], deliveryProblem: 'Send unconfirmed.' });
  draftMemory.set('child', { prompt: 'Unsent child text.', attachments: [], deliveryProblem: null });
  const quote = {
    kind: 'quoted-turn', sourceThread: 'child', replyId: 'turn-1', sourceTitle: 'Proof',
    text: 'Found the change.\n\nOnly the unit checks ran.',
  } as const;
  expect(addStoredQuote('parent', quote)).toBe('added');
  expect(addStoredQuote('parent', quote)).toBe('already');
  expect(draftMemory.get('parent')).toMatchObject({
    prompt: 'Unsent parent text.', deliveryProblem: 'Send unconfirmed.', context: [{ source: quote }],
  });
  expect(draftMemory.get('child')).toEqual({
    prompt: 'Unsent child text.', attachments: [], deliveryProblem: null,
  });
});
