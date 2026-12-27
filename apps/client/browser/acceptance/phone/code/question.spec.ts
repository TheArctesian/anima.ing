import type { Page, Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../gallery/code-phone/answers';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { prompt, questions, summary } from './questions/question-hub';

test.use({
  hasTouch: true, signedIn: true, reducedMotion: 'reduce',
  userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
});

async function phone(page: Page, width: number) {
  await page.setViewportSize({ width, height: width === 320 ? 700 : 844 });
  await installDesktopShell(page.context(), EVERY_STATE);
  await installCodeAnswers(page.context());
  await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 320 ? 'dark' : 'light');
}

async function capture(page: Page, name: string) {
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function readable(button: Locator) {
  await button.evaluate(el => { el.scrollIntoView({ block: 'center' }); });
  await expect(button).toBeInViewport({ ratio: 0.99 });
  const size = await button.evaluate(el => ({
    height: el.getBoundingClientRect().height,
    overflow: el.scrollWidth > el.clientWidth + 1 || el.scrollHeight > el.clientHeight + 1,
  }));
  expect(size.height).toBeGreaterThanOrEqual(44);
  expect(size.overflow).toBe(false);
}

for (const width of [320, 390]) {
  test('DS-14: recover a delivered phone answer without resubmitting at ' + String(width) + 'px', async ({ page, watch }) => {
    await phone(page, width);
    const state = await questions(page);
    let release: (() => void) | undefined;
    const delivered = new Promise<void>(resolve => { release = resolve; });
    await page.route(HUB_ORIGIN + '/graphql', async route => {
      if (route.request().postData()?.includes('MobileRemoteAnswer')) await delivered;
      await route.fallback();
    });
    await page.goto('/code');
    const group = page.getByRole('list', { name: 'Needs you' });
    await expect(group.getByText(prompt.text)).toBeVisible();
    if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    const compare = group.getByRole('button', { name: /Compare both versions/ });
    await expect(compare).toBeEnabled();
    await readable(group.getByRole('button', { name: /Review the latest/ }));
    await readable(compare);
    await capture(page, 'choices');
    try {
      await compare.tap();
      await expect(group.getByText(/Checking the action/)).toBeVisible();
      await expect(compare).toBeDisabled();
    } finally {
      release?.();
    }
    const status = group.getByRole('button', { name: 'Check answer status' });
    await expect(status).toBeEnabled();
    await expect(compare).toBeDisabled();
    await readable(status);
    await capture(page, 'sent');
    expect(state.sent).toHaveLength(1);
    const [input] = state.sent;
    expect(input).toMatchObject({
      thread: 'attention', request: prompt.request, revision: 8, process: 'reviewer',
      answer: { kind: 'question', answers: [{ key: 'review', values: [{ kind: 'choice', id: '1' }] }] },
    });
    await page.reload();
    await expect(status).toBeEnabled();
    await expect(compare).toBeDisabled();
    expect(state.checked).toContain(input?.command);
    state.confirmed = true;
    await status.tap();
    await expect(group).toHaveCount(0);
    await expect(page.getByRole('link', { name: /Review checkout/ })).toContainText('Done');
    expect(state.sent).toHaveLength(1);
    expect(watch.pageErrors).toEqual([]);
  });
}

test('DS-14: a withdrawn live offer prevents a stale choice reaching the computer', async ({ page, watch }) => {
  await phone(page, 390);
  const state = await questions(page);
  await page.goto('/code');
  const group = page.getByRole('list', { name: 'Needs you' });
  const choice = group.getByRole('button', { name: /Review the latest/ });
  await expect(choice).toBeEnabled();
  state.changed = true;
  await choice.press('Enter');
  await expect(group.getByText(/does not take an answer now/)).toBeVisible();
  await expect(choice).toBeEnabled();
  await capture(page, 'withdrawn');
  await page.getByRole('button', { name: 'Find a conversation' }).tap();
  await page.getByRole('searchbox', { name: 'Search conversations' }).fill('checkout');
  await expect(page.getByRole('list', { name: 'Threads found' }).getByText('Needs you')).toBeVisible();
  expect(state.sent).toEqual([]);
  expect(watch.pageErrors).toEqual([]);
});

test('DS-14: a phone without an operator or a choice cannot send an answer', async ({ page, watch }) => {
  await phone(page, 390);
  let hasOperator = false;
  const state = await questions(page);
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const request = route.request().postData();
    if (!hasOperator && request?.includes('MobileRemoteOperator')) return route.fulfill({ json: { data: { me: null } } });
    if (hasOperator && request?.includes('MobileThreadInbox')) {
      const row = { ...summary('needs_you'), question: { ...prompt, choices: [] } };
      const agentThreads = { nodes: [row], pageInfo: { endCursor: null, hasNextPage: false } };
      return route.fulfill({ json: { data: { agentThreads } } });
    }
    await route.fallback();
  });
  await page.goto('/code');
  const list = page.getByRole('list', { name: 'Needs you' });
  await expect(list.getByText(prompt.text)).toBeVisible();
  await expect(list.getByRole('button')).toHaveCount(0);
  await capture(page, 'read-only');
  hasOperator = true;
  await page.reload();
  await expect(list.getByRole('button', { name: 'Pin Review checkout' })).toBeAttached();
  await expect(list.getByText(prompt.text)).toBeVisible();
  await expect(list.getByRole('button', { name: /Review the latest|Compare both versions/ })).toHaveCount(0);
  expect(state.sent).toEqual([]);
  expect(watch.pageErrors).toEqual([]);
});
