/**
 * One tap on a choice of the question in a row of the Code tab (TH185). The answer goes through the path of the thread
 * view (R-429): the live offer of the computer names the process, the revision and the ID of each choice, and the hub
 * records the answer with `answerAgentThreadRequest`. The label that the person tapped must match exactly one choice of
 * the one question of the request that the offer still holds; else nothing is sent and the thread view answers.
 */
import type { AgentThreadAnswerPayload } from '$lib/hub/generated/graphql';
import type { ControlOffer } from '../api';

export interface ChoiceAnswer {
  readonly process: string;
  readonly revision: number;
  readonly request: string;
  readonly answer: AgentThreadAnswerPayload;
}

export type Chosen = { readonly ok: true; readonly value: ChoiceAnswer } | { readonly ok: false; readonly reason: string };

const CHANGED = 'The question changed on the computer. Open the thread to answer it.';

/** The answer that sends `label` for `request`, from the offer as the computer gives it now. */
export function choiceAnswer(offer: ControlOffer | null, request: string, label: string): Chosen {
  if (offer === null || !offer.actions.includes('answer')) return { ok: false, reason: 'The computer does not take an answer now.' };
  const asked = offer.requests.find(({ id }) => id === request);
  const questions = asked?.kind === 'question' ? asked.questions ?? [] : [];
  const [question] = questions;
  if (question === undefined || questions.length !== 1 || question.many) return { ok: false, reason: CHANGED };
  const matching = question.choices.filter((choice) => choice.label === label);
  const [choice] = matching;
  if (choice === undefined || matching.length !== 1) return { ok: false, reason: CHANGED };
  return {
    ok: true,
    value: {
      process: offer.process,
      revision: offer.revision,
      request,
      answer: { kind: 'question', answers: [{ key: question.key, values: [{ kind: 'choice', id: choice.id }] }] },
    },
  };
}

/** Whether a retry of `sent` may go: the offer is the same process and revision, and it still holds the request. */
export function stillOffered(offer: ControlOffer | null, sent: ChoiceAnswer): boolean {
  return offer !== null && offer.process === sent.process && offer.revision === sent.revision
    && offer.actions.includes('answer') && offer.requests.some(({ id }) => id === sent.request);
}
