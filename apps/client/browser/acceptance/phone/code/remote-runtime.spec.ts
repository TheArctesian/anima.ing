import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installCodeAnswers } from '../../../gallery/code-phone/answers';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

test.use({
  signedIn: true, hasTouch: true, reducedMotion: 'reduce',
  userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
});

const id = 'example-labs/code-reviewer-instruct:14b-q4_K_M';
const prompt = 'Summarise this change';

async function runtimeFixture(page: Page) {
  const starts: unknown[] = [], reads: unknown[] = [];
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: { input: { launch: string } } };
    if (query.includes('MobileRemoteModels')) {
      reads.push(variables);
      if (reads.length === 1) return route.fulfill({ json: { errors: [{ message: 'Unavailable', extensions: { code: 'CONFLICT' } }] } });
      const models = ['@ollama/' + id, '@lmstudio/other', '@ollama/invalid id', '@ollama/' + id];
      return route.fulfill({ json: { data: { agentThreadLocalModels: models } } });
    }
    if (query.includes('MobileRemoteStart')) {
      starts.push(variables.input);
      const startAgentThread = { launch: variables.input.launch, state: 'queued', binding: 'waiting' };
      return route.fulfill({ json: { data: { startAgentThread } } });
    }
    return route.fallback();
  });
  return { reads, starts };
}

async function show(page: Page, control: Locator, name: string) {
  await control.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
  await expect(control).toBeInViewport({ ratio: 1 });
  expect(await control.evaluate(node => {
    const box = node.getBoundingClientRect();
    return box.height >= 44 && node.scrollWidth <= node.clientWidth && node.contains(document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2));
  })).toBe(true);
}

async function checkLaunch(page: Page) {
  const form = page.locator('form').filter({ has: page.getByLabel('First prompt') });
  const agent = form.getByRole('button', { name: 'Choose agent and access' });
  const mode = form.getByText('Supervised', { exact: true });
  await expect(mode).toBeVisible();
  const frame = await form.evaluate(el => el.getBoundingClientRect().right);
  expect(await agent.evaluate(el => el.getBoundingClientRect().right)).toBeLessThanOrEqual(frame);
  // Each agent name word must fit on a single line even when the two words stack.
  expect(await agent.evaluate(el => {
    const text = document.createRange();
    const label = Array.from(el.childNodes).find(child => child.nodeType === Node.TEXT_NODE && child.textContent?.trim());
    if (!label) throw new Error('Missing agent label');
    text.selectNodeContents(label);
    return new Set(Array.from(text.getClientRects(), rect => Math.round(rect.top))).size;
  })).toBeLessThanOrEqual(2);
  expect(await mode.evaluate(el => {
    const text = document.createRange();
    text.selectNodeContents(el);
    return new Set(Array.from(text.getClientRects(), rect => Math.round(rect.top))).size;
  })).toBe(1);
}

for (const [width, scale] of [[320, 200], [320, 100], [390, 100], [1280, 100]] as const) {
  test('DS-14: refresh shared runtimes and launch only a supervised model at ' + String(width) + 'px at ' + String(scale) + '%', async ({ page, context, watch }) => {
    await page.setViewportSize({ width, height: width === 320 ? 640 : 844 });
    await context.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 320 ? 'dark' : 'light');
    await installDesktopShell(context, EVERY_STATE);
    await installCodeAnswers(context);
    const { reads, starts } = await runtimeFixture(page);
    await page.goto('/code');
    const action = (name: string) => page.getByRole('button', { name, exact: true });
    await action('New thread').tap();
    await action('Choose project').tap();
    await page.getByRole('button', { name: /srv\/work\/anima/ }).tap();
    await page.getByLabel('Requested access').selectOption('ask');
    await action('Done').tap();
    await page.getByLabel('First prompt').fill(prompt);
    if (scale === 200) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    await page.evaluate(() => document.fonts.ready);
    expect(reads).toEqual([]);
    const summary = page.locator('summary').filter({ hasText: /^Model ·/ });
    await expect(summary).toHaveText('Model · Provider default');
    await show(page, summary, 'model');
    const chevron = summary.locator('svg[aria-hidden="true"]');
    await expect(chevron).toBeVisible();
    await expect(summary).toHaveCSS('list-style-type', 'none');
    await expect(chevron).toHaveCSS('transform', 'none');
    await chevron.tap();
    await expect(chevron).toHaveCSS('transform', 'matrix(-1, 0, 0, -1, 0, 0)');
    await expect(page.getByText(/Shared list unavailable/)).toBeVisible();
    await action('Ollama').tap();
    await expect(page.getByRole('alert')).toContainText('Choose an installed model');
    await expect(action('Start thread')).toBeDisabled();
    const refresh = action('Refresh models');
    await show(page, refresh, 'unavailable');
    await refresh.tap();
    const installed = page.getByRole('group', { name: 'Installed models' });
    await expect(installed.getByRole('button')).toHaveText([id]);
    await show(page, action(id), 'available');
    const bottom = await installed.evaluate(node => node.getBoundingClientRect().bottom);
    expect(await refresh.evaluate(node => node.getBoundingClientRect().top)).toBeGreaterThan(bottom);
    await action(id).tap();
    await expect(action(id)).toHaveAttribute('aria-pressed', 'true');
    await expect(page.getByLabel('Installed model ID')).toHaveValue(id);
    await summary.press('Enter');
    await expect(installed).toBeHidden();
    await expect(summary).toBeFocused();
    await expect(summary).toContainText(id);
    await expect(chevron).toHaveCSS('transform', 'none');
    await show(page, summary, 'selected');
    await expect(page.getByLabel('First prompt')).toHaveValue(prompt);
    await expect(action('Start thread')).toBeEnabled();
    expect(starts).toEqual([]);
    await show(page, action('Start thread'), 'ready');
    await checkLaunch(page);
    await action('Start thread').tap();
    await expect(page.getByText('Waiting for the computer to accept the start.')).toBeVisible();
    expect(starts).toEqual([expect.objectContaining({ device: 'dev-2', folder: '/srv/work/anima', access: 'local_ask', localModel: '@ollama/' + id, prompt })]);
    expect(reads).toEqual([{ device: 'dev-2' }, { device: 'dev-2' }]);
    expect(watch.pageErrors).toEqual([]);
  });
}
