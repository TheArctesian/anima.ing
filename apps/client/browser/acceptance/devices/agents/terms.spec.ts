import type { Page } from '@playwright/test';
import { getOperationAST, graphql, parse } from 'graphql';
import { expect, test } from '../../../test-hub';
import { loadFixtures } from '../../../synthetic/fixtures';
import { fieldFromFixtures, loadSchema } from '../../../synthetic/graphql/graphql-schema';
import { deviceOf, newHubState } from '../../../synthetic/model';
import { DEVICE_IDS } from '../../screens';

test.use({ signedIn: true, reducedMotion: 'reduce', actionTimeout: 15_000 });

const CODEX = { program: 'codex', vendor: 'OpenAI', verdict: 'restricted', checkedOn: '2026-11-29', url: 'https://openai.com/policies/row-terms-of-use/', revision: 'r1', confirmedAt: null as string | null };

/** The device takes its metrics from its daemon, so its page shows the agents. */
async function daemonDevice(page: Page) {
  const loaded = loadFixtures();
  const devices = loaded.devices.map((row) => (row.id === DEVICE_IDS.macMini ? { ...row, metricsSource: 'DAEMON' } : row));
  const state = newHubState({ ...loaded, devices }, () => new Date());
  const row = { ...CODEX };
  const answers: string[] = [];
  await page.route('**/graphql', async (route) => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: { id?: string; input?: { answer: string } } };
    const operation = getOperationAST(parse(query))?.name?.value ?? '';
    const ofDevice = variables.id === DEVICE_IDS.macMini && !operation.startsWith('AgentTerms');
    if (!ofDevice && !operation.startsWith('AgentTerms')) return route.fallback();
    if (variables.input && operation === 'AgentTermsAnswer') {
      answers.push(variables.input.answer);
      row.confirmedAt = variables.input.answer === 'confirm' ? '2026-12-27T10:00:00Z' : null;
    }
    const device = deviceOf(state, DEVICE_IDS.macMini);
    return route.fulfill({ json: await graphql({ schema: loadSchema(), source: query, variableValues: variables, fieldResolver: fieldFromFixtures, rootValue: { device, agentTerms: [row], answerAgentTerms: row } }) });
  });
  return answers;
}

for (const size of [{ width: 390, height: 844 }, { width: 1280, height: 860 }]) {
  test(`THR-233: the terms of an agent are confirmed and withdrawn on a device page of ${String(size.width)} px`, async ({ page, watch }) => {
    await page.setViewportSize(size);
    const answers = await daemonDevice(page);
    await page.goto(`/devices/${DEVICE_IDS.macMini}`);
    await page.getByRole('tabpanel', { name: 'Overview' }).getByText('Device details', { exact: true }).click();
    const card = page.getByRole('region', { name: 'Agents' });
    await card.getByRole('button', { name: 'Confirm Codex' }).click();
    const dialog = page.getByRole('dialog', { name: 'Use Codex on mac-mini?' });
    await expect(dialog).toContainText('go to OpenAI');
    await expect(dialog.getByRole('button', { name: 'Confirm', exact: true })).toBeInViewport({ ratio: 1 });
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    await dialog.getByRole('button', { name: 'Not now' }).click();
    await expect(dialog).toBeHidden();
    await card.getByRole('button', { name: 'Confirm Codex' }).click();
    await dialog.getByRole('button', { name: 'Confirm', exact: true }).click();
    await expect(card.getByText('Confirmed', { exact: true })).toBeVisible();
    await card.getByRole('button', { name: 'Withdraw Codex' }).click();
    await expect(card.getByText('Not confirmed')).toBeVisible();
    expect(answers).toEqual(['not_now', 'confirm', 'withdraw']);
    expect(watch.pageErrors).toEqual([]);
  });
}
