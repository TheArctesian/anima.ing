import type { Locator, Page, TestInfo } from '@playwright/test';
import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers, THREAD } from '../../../../gallery/code-phone/answers';
import { HUB_ORIGIN } from '../../../../synthetic/access';

const prompt = 'Make a bot to check the build every night.';
const answer = 'Here is the draft. Choose a repository to finish setting it up.';
const name = 'nightly-checks';
const instructions = 'Run the build each night and report any failures.';
const output = JSON.stringify({ draft: {
  name, instructions, program: 'codex', anyDevice: true,
  schedule: { time: '02:30', days: ['MON', 'TUE', 'WED', 'THU', 'FRI'], timeZone: 'Europe/London' },
}, missing: ['repository'] });
const events = [
  { kind: 'tool_call', id: 'draft', name: 'mcp__anima__anima_bot_draft', input: '{}', parent: null },
  { kind: 'tool_output', id: 'draft', output, failed: false, parent: null },
  { kind: 'message', text: answer, parent: null },
  { kind: 'turn_ended', outcome: 'completed', detail: null },
];
const entries = [
  { sequence: '1', content: { change: 'prompt', text: prompt, source: 'person' } },
  ...events.map((event, index) => ({ sequence: String(index + 2), content: { change: 'said', event } })),
];

// The first refreshed snapshot may replace the transcript while scrolling.
async function revealMessage(target: Locator) {
  await expect(async () => {
    await target.scrollIntoViewIfNeeded();
    await expect(target).toBeInViewport({ timeout: 500 });
  }).toPass({ timeout: 5000 });
}

async function checkSchedule(page: Page, info: TestInfo, width: number) {
  const form = page.getByRole('dialog', { name: 'New bot' });
  await expect(form.getByRole('textbox', { name: 'Name', exact: true })).toHaveValue(name);
  await expect(form).toHaveCSS('opacity', '1');
  await page.screenshot({ path: info.outputPath('review.png'), scale: 'css', animations: 'disabled' });
  await expect(form).toBeInViewport({ ratio: 1 });
  const cancel = form.getByRole('button', { name: 'Cancel', exact: true });
  await expect(cancel).toBeInViewport({ ratio: 1 });
  await expect(form.getByRole('button', { name: 'Create', exact: true })).toBeInViewport({ ratio: 1 });
  const body = form.locator('.body');
  expect(await body.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
  expect(await form.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
  const zone = form.getByRole('textbox', { name: 'Time zone' });
  await expect(zone).toHaveValue('Europe/London');
  await zone.scrollIntoViewIfNeeded();
  await expect(zone).toBeInViewport({ ratio: 1 });
  expect(await zone.evaluate(input => input.scrollWidth <= input.clientWidth + 1)).toBe(true);
  await page.screenshot({ path: info.outputPath('schedule.png'), scale: 'css' });
  await page.setViewportSize({ width: 844, height: 320 });
  await zone.scrollIntoViewIfNeeded();
  await page.screenshot({ path: info.outputPath('landscape.png'), scale: 'css', animations: 'disabled' });
  await expect(zone).toBeInViewport({ ratio: 1 });
  await expect(cancel).toBeInViewport({ ratio: 1 });
  await expect(form.getByRole('button', { name: 'Create', exact: true })).toBeInViewport({ ratio: 1 });
  await expect(zone).toHaveValue('Europe/London');
  if (width === 600) await cancel.press('Enter');
  else await cancel.tap();
  await expect(form).toBeHidden();
}

for (const [width, theme, scale, userAgent] of [
  [320, 'dark', 200, ANDROID], [390, 'light', 100, IPHONE], [600, 'dark', 100, ANDROID],
] as const) {
  test.describe('Code messages at ' + String(width) + 'px', () => {
    test.use({ signedIn: true, hasTouch: true, userAgent, reducedMotion: 'reduce', viewport: { width, height: 844 } });
    test('Review a bot draft after the person and agent messages', async ({ page, context, watch }, info) => {
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.route(HUB_ORIGIN + '/graphql', async route => {
        const { query } = route.request().postDataJSON() as { query: string };
        if (!/MobileThreadSnapshot|MobileThreadSummaryRefresh/.test(query)) return route.fallback();
        return route.fulfill({ json: { data: { agentThread: { ...THREAD, summary: { ...THREAD.summary, title: 'Nightly checks' }, entries, lastSequence: '5' } } } });
      });
      await page.goto('/code?thread=attention');
      const list = page.getByRole('list', { name: 'Recent messages' });
      const rows = list.getByRole('listitem');
      await expect(rows).toHaveCount(3);
      await page.evaluate(async percent => {
        document.documentElement.style.fontSize = String(percent) + '%';
        await document.fonts.ready;
      }, scale);
      await expectPhoneFrame(page);
      await expect(rows.first().getByRole('heading', { name: 'You' })).toBeAttached();
      await expect(rows.first()).toContainText(prompt);
      await expect(rows.nth(1).getByRole('heading', { name: 'Codex' })).toBeVisible();
      await expect(rows.nth(1)).toContainText(answer);
      await revealMessage(rows.first());
      await page.screenshot({ path: info.outputPath('messages.png'), scale: 'css' });
      const card = rows.last().getByRole('group', { name: 'Bot draft' });
      await expect(card).toContainText(name);
      await expect(card).toContainText(instructions);
      const review = card.getByRole('button', { name: 'Review in New bot' });
      await revealMessage(review);
      await page.screenshot({ path: info.outputPath('action.png'), scale: 'css' });
      await expect(review).toBeInViewport({ ratio: 1 });
      expect(await review.evaluate(button => button.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
      expect(await card.getByText(instructions).evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
      expect(await card.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
      await page.screenshot({ path: info.outputPath('draft.png'), scale: 'css' });
      if (width === 600) {
        await review.focus();
        await expect(review).toBeFocused();
        await page.keyboard.press('Enter');
      } else await review.tap();
      await checkSchedule(page, info, width);
      if (width === 600) await expect(review).toBeFocused();
      await expect(card).toContainText(name);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
