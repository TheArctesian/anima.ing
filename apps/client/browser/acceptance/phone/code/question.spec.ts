import type { Page, Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { installCodeAnswers, THREAD } from '../../../gallery/code-phone/answers';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { prompt, questions, summary } from './question-hub';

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

test('DS-14: retry a missing conversation and browse history from a stopped session', async ({ page, watch }) => {
  await phone(page, 320);
  let reads = 0;
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const operation = route.request().postData();
    if (operation?.includes('MobileRemoteControl')) return route.fulfill({ json: { data: { agentThreadControl: { thread: 'attention', offer: null } } } });
    if (!operation?.includes('MobileThreadSnapshot')) return route.fallback();
    const thread = ++reads === 1 ? null : { summary: summary('stopped'), lastSequence: '0', entries: [] };
    await route.fulfill({ json: { data: { agentThread: thread } } });
  });
  await page.goto('/code?thread=attention');
  await expect(page.getByText('This thread is no longer on the hub.')).toBeVisible();
  await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
  await readable(page.getByRole('button', { name: 'Try again' }));
  await capture(page, 'missing');
  await page.getByRole('button', { name: 'Try again' }).tap();
  const empty = page.getByText('No shared messages');
  await expect(empty).toBeVisible();
  await expect(empty).toBeInViewport({ ratio: 0.99 });
  await capture(page, 'empty');
  await expect(page.getByText('Stopped', { exact: true })).toBeVisible();
  await readable(page.getByRole('button', { name: 'Browse history' }));
  await capture(page, 'stopped');
  await page.getByRole('button', { name: 'Browse history' }).tap();
  await expect(page.getByRole('dialog', { name: 'History' })).toBeVisible();
  expect(reads).toBe(2);
  expect(watch.pageErrors).toEqual([]);
});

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

test('DS-14: keep the transcript through a failed refresh and recover on return', async ({ page, watch }) => {
  await phone(page, 390);
  let fail = false;
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const operation = route.request().postData();
    if (operation?.includes('MobileThreadSnapshot')) {
      return route.fulfill({ json: { data: { agentThread: { ...THREAD, summary: summary('starting') } } } });
    }
    if (!operation?.includes('MobileThreadSummaryRefresh')) return route.fallback();
    if (fail) return route.fulfill({ json: { errors: [{ message: 'Temporary interruption', extensions: { code: 'INTERNAL' } }] } });
    await route.fulfill({ json: { data: { agentThread: { summary: summary('working'), lastSequence: THREAD.lastSequence } } } });
  });
  await page.goto('/code?thread=attention');
  await expect(page.getByText('Starting', { exact: true })).toBeVisible();
  fail = true;
  await page.evaluate(() => window.dispatchEvent(new Event('online')));
  const stale = page.getByText(/Showing the last known state/);
  await expect(stale).toBeVisible();
  await expect(page.getByText('Did the tests pass?')).toBeVisible();
  await capture(page, 'stale');
  fail = false;
  await page.evaluate(() => window.dispatchEvent(new Event('online')));
  await expect(stale).toHaveCount(0);
  await expect(page.getByText('Working', { exact: true })).toBeVisible();
  await expect(page.getByText('Did the tests pass?')).toHaveCount(1);
  await capture(page, 'recovered');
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

for (const width of [320, 390]) {
  test('DS-14: send the edited phone answer or an explicitly reselected preset at ' + String(width) + 'px', async ({ page, watch }) => {
    await phone(page, width);
    const state = await questions(page, true);
    await page.goto('/code?thread=attention');
    const preset = page.getByRole('radio', { name: /Review the latest/ });
    const custom = page.getByRole('radio', { name: 'Write an answer' });
    const text = page.getByRole('textbox', { name: 'Written answer for ' + prompt.text });
    const submit = page.getByRole('button', { name: 'Send answer' });
    await preset.check();
    await text.fill('  ');
    await expect(custom).toBeChecked();
    await submit.tap();
    await expect(text).toBeFocused();
    await expect(text).toHaveAccessibleDescription(/Answer each question/);
    expect(state.sent).toEqual([]);
    const reply = 'Check the signed release only.';
    await text.fill(reply);
    await expect(custom).toBeChecked();
    await expect(text).toHaveAccessibleDescription('');
    await preset.check();
    await expect(text).toHaveValue(reply);
    if (width === 320) { await text.press('End'); await text.press('!'); }
    await expect(width === 320 ? custom : preset).toBeChecked();
    await readable(submit);
    await capture(page, 'written-answer');
    await submit.tap();
    await expect.poll(() => state.sent.length).toBe(1);
    const value = width === 320 ? { kind: 'free_text', text: reply + '!' } : { kind: 'choice', id: '0' };
    expect(state.sent[0]?.answer).toEqual({ kind: 'question', answers: [{ key: 'review', values: [value] }] });
    expect(watch.pageErrors).toEqual([]);
  });
}
