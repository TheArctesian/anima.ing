import type { Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../../../synthetic/access';

export async function attachmentTransport(page: Page) {
  const parts: { name: string; batch: string; bytes: string; part: number; total: number }[] = [];
  const prompts: { prompt: string; files?: string }[] = [];
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query, variables } = route.request().postDataJSON() as {
      query: string; variables: { input: typeof parts[number] & typeof prompts[number] };
    };
    if (query.includes('MobileRemotePrompt')) prompts.push(variables.input);
    if (!query.includes('MobileRemotePart')) return route.fallback();
    parts.push(variables.input);
    return route.fulfill({ json: { data: { uploadAgentThreadPart: true } } });
  });
  return { parts, prompts };
}
