import type { Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../../synthetic/access';

interface Submission {
  thread: string;
  command: string;
  prompt: string;
}

export async function followUps(page: Page, loseResponse = false) {
  const sent: Submission[] = [];
  const checked: string[] = [];
  const state = { sent, checked, recorded: false };
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query, variables } = route.request().postDataJSON() as {
      query: string; variables: { input: Submission; command: string };
    };
    if (query.includes('MobileRemotePrompt')) {
      sent.push(variables.input);
      if (loseResponse && sent.length === 1) {
        return route.fulfill({ json: { errors: [{ message: 'Missing receipt', extensions: { code: 'INTERNAL' } }] } });
      }
      const receipt = { command: variables.input.command, state: sent.length === 1 ? 'refused' : 'delivered', cause: null };
      return route.fulfill({ json: { data: { sendAgentThreadPrompt: receipt } } });
    }
    if (!query.includes('MobileRemoteCommand')) return route.fallback();
    checked.push(variables.command);
    if (loseResponse && sent.length === 1) {
      return route.fulfill({ json: { errors: [{ message: 'Missing receipt', extensions: { code: 'INTERNAL' } }] } });
    }
    const receipt = { command: variables.command, state: state.recorded ? 'recorded' : 'delivered', cause: null };
    await route.fulfill({ json: { data: { agentThreadCommand: receipt } } });
  });
  return state;
}
