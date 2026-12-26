import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../gallery/code-phone/answers';
import { HUB_ORIGIN } from '../../../synthetic/access';

test.use({
  hasTouch: true, signedIn: true, reducedMotion: 'reduce',
  userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
});

interface Submission {
  thread: string;
  command: string;
  prompt: string;
}

async function followUps(page: Page, loseResponse = false) {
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

async function touchTarget(button: Locator) {
  await button.scrollIntoViewIfNeeded();
  await expect(button).toBeInViewport({ ratio: 0.99 });
  const fits = await button.evaluate(el => {
    const { width, height } = el.getBoundingClientRect();
    return { width, height, clipped: el.scrollWidth > el.clientWidth + 1 };
  });
  expect(fits.clipped).toBe(false);
  expect(fits.width).toBeGreaterThanOrEqual(44);
  expect(fits.height).toBeGreaterThanOrEqual(44);
}

for (const width of [320, 390]) {
  test('DS-14: retain a refused follow-up until the corrected message is confirmed at ' + String(width) + 'px', async ({ page, context, watch }, info) => {
    await page.setViewportSize({ width, height: width === 320 ? 568 : 844 });
    await installDesktopShell(context, EVERY_STATE);
    await installCodeAnswers(context);
    await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 320 ? 'dark' : 'light');
    const state = await followUps(page);
    await page.goto('/code?thread=attention');
    const actions = page.getByRole('region', { name: 'Thread actions' });
    const input = actions.getByRole('textbox', { name: 'Follow-up' });
    const send = actions.getByRole('button', { name: 'Send follow-up' });
    const status = actions.getByRole('status');
    await expect(send).toBeDisabled();
    await actions.getByRole('button', { name: 'Run tests' }).tap();
    await expect(input).toHaveValue('Run tests');
    await touchTarget(send);
    await send.tap();
    await expect(status).toContainText('refused the action');
    await expect(input).toHaveValue('Run tests');
    await expect(input).toBeEditable();
    await page.screenshot({ path: info.outputPath('refused.png'), animations: 'disabled', scale: 'css' });

    const corrected = 'Run checkout tests only';
    await input.fill(corrected);
    await send.tap();
    await expect(status).toContainText('Waiting for its result');
    await expect(input).toHaveValue(corrected);
    await expect(input).toBeDisabled();
    await expect(send).toBeDisabled();
    const check = actions.getByRole('button', { name: 'Check follow-up status' });
    await page.screenshot({ path: info.outputPath('pending.png'), animations: 'disabled', scale: 'css' });
    await touchTarget(check);
    const before = state.checked.length;
    await check.tap();
    await expect.poll(() => state.checked.length).toBeGreaterThan(before);
    await expect(check).toBeEnabled();
    state.recorded = true;
    await page.evaluate(() => window.dispatchEvent(new Event('online')));
    await expect(status).toContainText('confirmed the action');
    await expect(check).toHaveCount(0);
    await expect(input).toBeEditable();
    await expect(input).toHaveValue('');
    await expect(send).toBeDisabled();
    await page.screenshot({ path: info.outputPath('confirmed.png'), animations: 'disabled', scale: 'css' });
    expect(state.sent).toMatchObject([
      { thread: 'attention', prompt: 'Run tests' },
      { thread: 'attention', prompt: corrected },
    ]);
    expect(new Set(state.sent.map(row => row.command)).size).toBe(2);
    expect([...new Set(state.checked)]).toEqual([state.sent[1]?.command]);
    expect(watch.pageErrors).toEqual([]);
  });
}

test('DS-14: retry a missing phone receipt using the original follow-up ID', async ({ page, context, watch }, info) => {
  await page.setViewportSize({ width: 320, height: 700 });
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
  const state = await followUps(page, true);
  await page.goto('/code?thread=attention');
  const actions = page.getByRole('region', { name: 'Thread actions' });
  const input = actions.getByRole('textbox', { name: 'Follow-up' });
  const message = 'Check the payment flow';
  await input.fill(message);
  await actions.getByRole('button', { name: 'Send follow-up' }).tap();
  await expect(input).toHaveValue(message);
  await expect(input).toBeDisabled();
  const retry = actions.getByRole('button', { name: 'Retry same follow-up' });
  await touchTarget(retry);
  await page.screenshot({ path: info.outputPath('retry.png'), animations: 'disabled', scale: 'css' });
  await retry.tap();
  await expect(actions.getByRole('status')).toHaveText(['Follow-up · Sent to the computer. Waiting for its result.']);
  await expect(retry).toHaveCount(0);
  expect(state.sent).toHaveLength(2);
  expect(state.sent[0]).toMatchObject({ thread: 'attention', prompt: message, command: expect.any(String) });
  expect(state.sent[1]).toEqual(state.sent[0]);
  expect(watch.pageErrors).toEqual([]);
});
