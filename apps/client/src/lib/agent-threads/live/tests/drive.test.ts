import { describe, expect, it } from 'vitest';
import { chosenAnswer, queueAction } from '../drive';
import type { Ask } from '../run';

describe('the controls that drive a thread', () => {
  it('TH109: a call of the queue names the prompt that waits `queued`, never `id`, which is the frame\'s own', () => {
    expect(queueAction({ call: 'requeue', id: 'p1', text: 'new' }, 't')).toEqual({ call: 'requeue', thread: 't', queued: 'p1', text: 'new' });
    expect(queueAction({ call: 'unqueue', id: 'p1' }, 't')).toEqual({ call: 'unqueue', thread: 't', queued: 'p1' });
    expect(queueAction({ call: 'send_queued', id: 'p1' }, 't')).toEqual({ call: 'send_queued', thread: 't', queued: 'p1' });
    expect(queueAction({ call: 'queue', text: 'later' }, 't')).toEqual({ call: 'queue', thread: 't', text: 'later' });
    expect(queueAction({ call: 'unqueue', queued: 'p2' }, 't')).toEqual({ call: 'unqueue', thread: 't', queued: 'p2' });
  });

  it('THR-030: the answers to questions go only when each question has a choice', () => {
    const ask: Ask = {
      kind: 'question',
      tool: 'AskUserQuestion',
      subject: '',
      diff: null,
      sessionRules: [],
      questions: [
        { key: 'a', header: null, text: 'Which?', choices: ['x', 'y'], many: false },
        { key: 'b', header: null, text: 'And?', choices: ['p', 'q'], many: true },
      ],
    };
    expect(chosenAnswer(ask, { a: ['x'] })).toBeNull();
    expect(chosenAnswer(ask, { a: ['x'], b: ['p', 'q'] })).toEqual({
      answer: 'choose',
      answers: [
        ['a', 'x'],
        ['b', 'p'],
        ['b', 'q'],
      ],
    });
  });
});
