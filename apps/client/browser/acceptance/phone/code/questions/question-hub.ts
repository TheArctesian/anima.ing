import type { Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../../../synthetic/access';

export const prompt = { request: '876a042a-d955-4456-9bb4-c9918ec8a0b7', text: 'Which version should I review?', choices: ['Review the latest saved draft', 'Compare both versions before deciding'] };
const offer = {
  process: 'reviewer', revision: 8, actions: ['answer'], stopTargets: [],
  requests: [{
    id: prompt.request, kind: 'question', subject: '', details: null, decisions: null, rules: null,
    questions: [{ key: 'review', text: prompt.text, many: false, freeText: false,
      choices: prompt.choices.map((label, index) => ({ id: String(index), label })) }],
  }],
};

export function summary(state: string) {
  return {
    id: 'attention', title: 'Review checkout', state, deviceId: 'dev-1', program: 'codex',
    repository: 'storefront', activityAt: new Date().toISOString(), onHub: false,
    question: state === 'needs_you' ? prompt : null,
  };
}

interface Submission {
  command: string;
  answer: unknown;
}

export async function questions(page: Page, freeText = false, mode: 'single' | 'multiple' | 'written' | 'grouped' = 'single') {
  const current = { ...offer, requests: offer.requests.map(request => ({
    ...request, questions: mode === 'grouped' ? request.questions.flatMap(question => [
      question,
      { ...question, key: 'checks', text: 'Which checks should I run?', many: true,
        choices: [{ id: 'lint', label: 'Lint' }, { id: 'unit', label: 'Unit tests' }] },
      { ...question, key: 'notes', text: 'Any other instructions?', choices: [], freeText: true },
    ]) : request.questions.map(question => ({
      ...question, freeText, many: mode === 'multiple', choices: mode === 'written' ? [] : question.choices,
    })),
  })) };
  const sent: Submission[] = [];
  const checked: string[] = [];
  const state = { confirmed: false, sent, checked, changed: false };
  const actions: Record<string, (values: Record<string, unknown>) => unknown> = {
    MobileThreadInbox: () => ({ agentThreads: {
      nodes: [summary(state.confirmed ? 'idle' : 'needs_you')],
      pageInfo: { endCursor: null, hasNextPage: false },
    } }),
    MobileRemoteControl: () => ({ agentThreadControl: { thread: 'attention', offer: state.changed ? null : current } }),
    MobileRemoteAnswer: ({ input }) => {
      const submission = input as Submission;
      sent.push(submission);
      return { answerAgentThreadRequest: { command: submission.command, state: 'delivered', cause: null } };
    },
    MobileRemoteCommand: ({ command }) => {
      checked.push(String(command));
      return { agentThreadCommand: { command, state: state.confirmed ? 'recorded' : 'delivered', cause: null } };
    },
  };
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: Record<string, unknown> };
    const reply = actions[/\b(?:query|mutation) (\w+)/.exec(query)?.[1] ?? ''];
    if (!reply) return route.fallback();
    await route.fulfill({ json: { data: reply(variables) } });
  });
  return state;
}
