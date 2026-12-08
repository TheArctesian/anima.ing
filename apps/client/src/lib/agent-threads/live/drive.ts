/** The rules of the controls that drive a thread (TH14, THR-017, THR-030). */

import type { Action, Answer, Ask, Effort } from './run';

export const EFFORTS: readonly Effort[] = ['low', 'medium', 'high', 'xhigh', 'max'];

export function askTitle(program: string, ask: Ask): string {
  switch (ask.kind) {
    case 'command':
      return `${program} asks to run a command`;
    case 'file_change':
      return `${program} asks to change a file`;
    case 'tool':
      return `${program} asks to use ${ask.tool}`;
    case 'question':
      return `${program} asks a question`;
  }
}

export const DECLINED = 'The person declined this.';

export function chosenAnswer(ask: Ask, chosen: Readonly<Record<string, readonly string[]>>): Answer | null {
  const answers: [string, string][] = [];
  for (const question of ask.questions) {
    const picks = chosen[question.key] ?? [];
    if (picks.length === 0) return null;
    for (const pick of picks) answers.push([question.key, pick]);
  }
  return { answer: 'choose', answers };
}

type Waiting = { readonly id: string } | { readonly queued: string };

export type QueueRequest =
  | { readonly call: 'queue'; readonly text: string }
  | ({ readonly call: 'requeue'; readonly text: string } & Waiting)
  | ({ readonly call: 'unqueue' } & Waiting)
  | ({ readonly call: 'send_queued' } & Waiting);

function waitingOf(request: Waiting): string {
  return 'queued' in request ? request.queued : request.id;
}

/** The runner names the waiting prompt `queued`, since a call frame holds its own `id` (TH109). */
export function queueAction(request: QueueRequest, thread: string): Action {
  switch (request.call) {
    case 'queue':
      return { call: 'queue', thread, text: request.text };
    case 'requeue':
      return { call: 'requeue', thread, queued: waitingOf(request), text: request.text };
    case 'unqueue':
      return { call: 'unqueue', thread, queued: waitingOf(request) };
    case 'send_queued':
      return { call: 'send_queued', thread, queued: waitingOf(request) };
  }
}
