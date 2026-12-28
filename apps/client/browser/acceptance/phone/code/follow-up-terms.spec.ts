import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../gallery/code-phone/answers';
import { HUB_ORIGIN } from '../../../synthetic/access';

const draft = 'Review the checkout tests again.';
const place = { device: 'dev-1', program: 'codex', revision: 'phone-fixture' };

async function fakeTerms(page: Page) {
  const calls: unknown[] = [];
  const row = {
    program: place.program, vendor: 'OpenAI', verdict: 'restricted', checkedOn: '2026-11-29',
    url: HUB_ORIGIN + '/synthetic-terms', revision: place.revision, confirmedAt: null as string | null,
  };
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query, variables } = route.request().postDataJSON() as {
      query: string; variables: { device: string; input: { answer: string; command: string; thread: string; prompt: string } };
    };
    if (query.includes('AgentTermsOnDevice')) {
      calls.push({ read: variables.device });
      return route.fulfill({ json: { data: { agentTerms: [row], device: { name: 'studio-mac' } } } });
    }
    if (query.includes('AgentTermsAnswer')) {
      calls.push(variables.input);
      if (variables.input.answer === 'confirm') row.confirmedAt = '2026-12-27T10:00:00Z';
      return route.fulfill({ json: { data: { answerAgentTerms: row } } });
    }
    if (!query.includes('MobileRemotePrompt')) return route.fallback();
    const { command, thread, prompt } = variables.input;
    calls.push({ thread, prompt, confirmed: row.confirmedAt !== null });
    const receipt = { command, state: 'recorded', cause: null };
    return route.fulfill({ json: { data: { sendAgentThreadPrompt: receipt } } });
  });
  return calls;
}

async function checkDialog(dialog: Locator) {
  await expect(dialog).toContainText('go to OpenAI');
  await expect.poll(() => dialog.evaluate(el => el.contains(document.activeElement))).toBe(true);
  expect(await dialog.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
  for (const name of ['Not now', 'Confirm']) {
    const button = dialog.getByRole('button', { name, exact: true });
    await expect(button).toBeInViewport({ ratio: 1 });
    expect(await button.evaluate(el => el instanceof HTMLElement ? Math.min(el.offsetHeight, el.offsetWidth) : 0)).toBeGreaterThanOrEqual(44);
    await expect.poll(() => button.evaluate(el => {
      const r = el.getBoundingClientRect();
      return el.contains(document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2));
    })).toBe(true);
  }
  await expect(dialog.locator('[data-solid]')).toHaveCSS('background-image', 'none');
}

async function visibleStatus(status: Locator) {
  await expect(status).toBeInViewport({ ratio: 1 });
  await expect.poll(() => status.evaluate(el => {
    const { left, top, width, height } = el.getBoundingClientRect();
    return [0.1, 0.5, 0.9].every(part => el.contains(document.elementFromPoint(left + width / 2, top + height * part)));
  })).toBe(true);
}

test.use({
  hasTouch: true, signedIn: true,
  userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
});

for (const width of [320, 390, 360]) {
  test('DS-14: keep a follow-up private until its agent terms are confirmed at ' + String(width) + 'px', async ({ page, context, watch }, info) => {
    const touch = width === 320;
    const activate = (button: Locator) => touch ? button.tap() : button.press('Enter');
    const theme = touch ? 'dark' : 'light';
    await page.setViewportSize({ width, height: touch ? 568 : 844 });
    await installDesktopShell(context, EVERY_STATE);
    await installCodeAnswers(context);
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.emulateMedia({ colorScheme: theme, reducedMotion: touch ? 'reduce' : 'no-preference' });
    const calls = await fakeTerms(page);
    await page.goto('/code?thread=attention');
    const actions = page.getByRole('region', { name: 'Thread actions' });
    const input = actions.getByRole('textbox', { name: 'Follow-up' });
    const send = actions.getByRole('button', { name: 'Send follow-up' });
    const status = actions.getByRole('status');
    const dialog = page.getByRole('dialog', { name: 'Use Codex on studio-mac?' });
    await expect(input).toBeEditable();
    if (width === 360) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    await input.fill(draft);
    await activate(send);
    await checkDialog(dialog);
    expect(calls).toEqual([{ read: place.device }]);
    await page.screenshot({ path: info.outputPath('terms.png'), scale: 'css', animations: 'disabled' });
    await activate(dialog.getByRole('button', { name: 'Not now' }));
    await expect(dialog).toBeHidden();
    await expect(status).toContainText('Nothing was sent. Confirm the terms of Codex to use it here.');
    await expect(input).toHaveValue(draft);
    await expect(input).toBeEditable();
    await expect(send).toBeEnabled();
    await expect(send).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath('declined.png'), scale: 'css', animations: 'disabled' });
    await visibleStatus(status);
    const refused = [{ read: place.device }, { ...place, answer: 'not_now' }];
    await expect.poll(() => calls).toEqual(refused);
    if (!touch) await expect(send).toBeFocused();
    await activate(send);
    await checkDialog(dialog);
    expect(calls).toEqual([...refused, { read: place.device }]);
    await activate(dialog.getByRole('button', { name: 'Confirm', exact: true }));
    await expect(dialog).toBeHidden();
    await expect(status).toContainText('The computer confirmed the action.');
    await visibleStatus(status);
    await expect(input).toHaveValue('');
    expect(calls).toEqual([...refused, { read: place.device }, { ...place, answer: 'confirm' }, { thread: 'attention', prompt: draft, confirmed: true }]);
    await page.screenshot({ path: info.outputPath('confirmed.png'), scale: 'css', animations: 'disabled' });
    expect(watch.pageErrors).toEqual([]);
  });
}
