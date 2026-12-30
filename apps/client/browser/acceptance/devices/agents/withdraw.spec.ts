import type { Page } from '@playwright/test';
import { getOperationAST, graphql, parse } from 'graphql';
import { expect, test } from '../../../test-hub';
import { loadFixtures } from '../../../synthetic/fixtures';
import { fieldFromFixtures, loadSchema } from '../../../synthetic/graphql/graphql-schema';
import { deviceOf, newHubState } from '../../../synthetic/model';
import { DEVICE_IDS } from '../../screens';

test.use({
  signedIn: true, reducedMotion: 'reduce', hasTouch: true, viewport: { width: 320, height: 700 },
  userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
});

const refusal = 'Withdrawal failed. Try again.';
const answer = { device: DEVICE_IDS.macMini, program: 'codex', revision: 'r1', answer: 'withdraw' };

async function deviceWithAgents(page: Page) {
  const loaded = loadFixtures();
  const devices = loaded.devices.map(row => row.id === DEVICE_IDS.macMini ? { ...row, metricsSource: 'DAEMON' } : row);
  const device = deviceOf(newHubState({ ...loaded, devices }, () => new Date()), DEVICE_IDS.macMini);
  const codex = {
    program: 'codex', vendor: 'OpenAI', verdict: 'restricted', checkedOn: '2026-11-29',
    url: 'https://example.invalid/terms', revision: 'r1', confirmedAt: '2026-12-27T10:00:00Z' as string | null,
  };
  const other = { ...codex, program: 'claude_code', vendor: 'Anthropic' };
  const answers: unknown[] = [];
  await page.route('**/graphql', async route => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: { id?: string; input?: unknown } };
    const operation = getOperationAST(parse(query))?.name?.value ?? '';
    if (variables.id !== DEVICE_IDS.macMini && !operation.startsWith('AgentTerms')) return route.fallback();
    if (operation === 'AgentTermsAnswer') {
      answers.push(variables.input);
      if (answers.length === 1) return route.fulfill({ json: { errors: [{ message: refusal, extensions: { code: 'INTERNAL' } }] } });
      codex.confirmedAt = null;
    }
    await route.fulfill({ json: await graphql({
      schema: loadSchema(), source: query, variableValues: variables, fieldResolver: fieldFromFixtures,
      rootValue: { device, agentTerms: [codex, other], answerAgentTerms: codex },
    }) });
  });
  return answers;
}

test('Retry a refused withdrawal on the correct device agent at 200% text', async ({ page, hub, watch }, info) => {
  const answers = await deviceWithAgents(page);
  await page.goto('/devices/' + DEVICE_IDS.macMini);
  await page.getByRole('tabpanel', { name: 'Overview' }).getByText('Device details', { exact: true }).tap();
  const card = page.getByRole('region', { name: 'Agents' });
  const withdraw = card.getByRole('button', { name: 'Withdraw Codex' });
  const other = card.getByRole('button', { name: 'Withdraw Claude Code' });
  await expect(withdraw).toBeVisible();
  await page.evaluate(async () => {
    document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  });
  await withdraw.evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await page.screenshot({ path: info.outputPath('before.png'), scale: 'css', animations: 'disabled' });
  expect(await card.evaluate(el => el.scrollWidth <= el.clientWidth + 1)).toBe(true);
  await withdraw.tap();
  const status = card.getByRole('status');
  await expect(status).toHaveText(refusal);
  await expect(withdraw).toBeEnabled();
  await expect(card.getByText('Confirmed', { exact: true })).toHaveCount(2);
  expect(answers).toEqual([answer]);
  await page.screenshot({ path: info.outputPath('failed.png'), scale: 'css', animations: 'disabled' });
  await expect(status).toBeInViewport({ ratio: 0.99, timeout: 2000 });
  expect(await status.evaluate(el => {
    const { bottom } = el.getBoundingClientRect();
    return bottom <= (document.querySelector('#main-nav')?.getBoundingClientRect().top ?? innerHeight);
  })).toBe(true);
  await expect(withdraw).toHaveAccessibleDescription(refusal);
  await expect(other).toHaveAccessibleDescription('');
  const point = await withdraw.evaluate(el => {
    const { x, y, width, height } = el.getBoundingClientRect();
    const hit = [0.1, 0.9].every(a => [0.1, 0.9].every(b => el.contains(document.elementFromPoint(x + width * a, y + height * b))));
    return { x: x + width / 2, y: y + height / 2, size: Math.min(width, height), hit };
  });
  expect(point.size).toBeGreaterThanOrEqual(44);
  expect(point.hit).toBe(true);
  await page.touchscreen.tap(point.x, point.y);
  await expect(card.getByRole('button', { name: 'Confirm Codex' })).toBeVisible();
  await expect(status).toHaveCount(0);
  await expect(other).toBeEnabled();
  await expect(card.getByText('Confirmed', { exact: true })).toHaveCount(1);
  await page.screenshot({ path: info.outputPath('retried.png'), scale: 'css', animations: 'disabled' });
  expect(answers).toEqual([answer, answer]);
  expect(hub.recording.foreignRequests).toBe(0);
  expect(watch.pageErrors).toEqual([]);
});
