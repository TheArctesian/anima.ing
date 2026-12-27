import { expectPhoneFrame } from '../../../gallery/code-phone/phone-frame';
import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../gallery/code-phone/answers';
import { HUB_ORIGIN } from '../../../synthetic/access';

const path = 'src/components/notifications/WelcomeMessage.ts';
const patch = ['--- a/' + path, '+++ b/' + path, '@@ -1 +1 @@', '-return "Hello";', '+return "Welcome";'].join('\n');
const command = 'diff --git a b\n-old\n+<button>Change</button>';

interface Submission {
  command: string;
  request: string;
  answer: { decision: string };
}

interface Queue {
  reply: Promise<'recorded' | 'refused'>;
  reordered: boolean;
  question?: boolean;
}

async function approval(page: Page, subject: string, details: string, queued: boolean | Queue = false) {
  await installDesktopShell(page.context(), EVERY_STATE);
  await installCodeAnswers(page.context());
  const sent: Submission[] = [];
  const offer = {
    process: 'p1', revision: 1, actions: ['answer'], stopTargets: [],
    requests: [{
      id: '876a042a-d955-4456-9bb4-c9918ec8a0b7', kind: 'approval', subject, details,
      decisions: ['allow_once', 'decline'], rules: [], questions: null,
    }],
  };
  if (queued) offer.requests.push({
    id: '876a042a-d955-4456-9bb4-c9918ec8a0b8', kind: 'approval', subject: 'Review the second request', details: command,
    decisions: ['allow_once', 'decline'], rules: [], questions: null,
  });
  const requests = typeof queued === 'object' && queued.question ? [offer.requests[0], {
    id: '876a042a-d955-4456-9bb4-c9918ec8a0b9', kind: 'question', subject: '', details: null, decisions: null, rules: null,
    questions: [{ key: 'review', text: 'Which version?', many: false, freeText: false, choices: [{ id: '1', label: 'Latest' }] }],
  }, offer.requests[1]] : offer.requests;
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: { input: Submission } };
    if (query.includes('MobileRemoteAnswer')) {
      sent.push(variables.input);
      return route.fulfill({ json: { data: { answerAgentThreadRequest: {
        command: variables.input.command, state: typeof queued === 'object' ? await queued.reply : 'recorded', cause: null,
      } } } });
    }
    if (!query.includes('MobileRemoteControl')) return route.fallback();
    const current = typeof queued === 'object' && queued.reordered
      ? { ...offer, revision: 2, requests: [...requests].reverse() } : { ...offer, requests };
    return route.fulfill({ json: { data: { agentThreadControl: { thread: 'attention', offer: current } } } });
  });
  await page.goto('/code?thread=attention');
  return sent;
}

async function reach(control: Locator) {
  await control.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(control).toBeInViewport({ ratio: 0.99 });
  expect(await control.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
  await control.tap({ trial: true });
}

async function checkPatch(source: Locator) {
  expect(await source.textContent()).toBe(patch);
  await expect(source.locator('.file')).toHaveCount(2);
  for (const [kind, channel] of [['added', 1], ['removed', 0]] as const) {
    const row = source.locator('.' + kind);
    await row.scrollIntoViewIfNeeded();
    await expect(row).toBeInViewport({ ratio: 0.99 });
    const rgb = await row.evaluate(node => getComputedStyle(node).color.match(/\d+/gu)?.map(Number));
    expect(rgb?.[channel]).toBeGreaterThan(rgb?.[1 - channel] ?? 255);
  }
}

async function checkLiteral(page: Page, subject: string, details: string, enlarged: boolean) {
  const sent = await approval(page, subject, details);
  const region = page.getByRole('region', { name: 'Needs you' });
  const summary = region.locator('summary');
  await expect(summary).toBeVisible();
  if (enlarged) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
  await page.evaluate(() => document.fonts.ready);
  await reach(summary);
  await summary.tap();
  await expectPhoneFrame(page);
  const source = region.locator('details pre');
  await expect(source).toBeVisible();
  expect(await source.textContent()).toBe(details);
  await expect(source.locator('*')).toHaveCount(0);
  expect(await region.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
  for (const name of ['Allow once', 'Decline']) await reach(region.getByRole('button', { name }));
  expect(sent).toEqual([]);
}

async function checkKeyboard(region: Locator, summary: Locator, engine: string, path: string) {
  const page = region.page();
  const source = region.locator('details pre');
  const reverse = engine === 'webkit' && process.platform === 'darwin' ? 'Shift+Alt+Tab' : 'Shift+Tab';
  await page.keyboard.press(reverse);
  await expect(summary).toBeFocused();
  await expect(summary).toBeInViewport({ ratio: 0.99 });
  await expect(summary).toHaveCSS('outline-style', 'solid');
  await summary.press('Space');
  await expect(region.locator('details[open]')).toHaveCount(0);
  await expect(source).toBeHidden();
  await expect(summary).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(source).toBeVisible();
  await expect(summary).toBeFocused();
  await expect(summary).toHaveCSS('outline-style', 'solid');
  await expectPhoneFrame(page);
  await page.screenshot({ path, animations: 'disabled', scale: 'css' });
}

async function expandedActions(region: Locator, allow: Locator, path: string) {
  await reach(region.getByRole('button', { name: 'Decline' }));
  await expect(allow).toBeInViewport({ ratio: 0.99 });
  await allow.tap({ trial: true });
  await expect(region.locator('details[open]')).toHaveCount(1);
  await region.page().screenshot({ path, animations: 'disabled', scale: 'css' });
}

async function checkInitialView(page: Page, summary: Locator, source: Locator, enlarged: boolean) {
  await expect(summary).toBeVisible();
  if (enlarged) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
  await page.evaluate(() => document.fonts.ready);
  await expect(source).toBeHidden();
  const region = page.getByRole('region', { name: 'Needs you' });
  for (const name of ['Allow once', 'Decline']) {
    await expect(region.getByRole('button', { name })).toBeInViewport({ ratio: 0.99 });
  }
}

const phones = [
  [320, 'dark', 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148'],
  [390, 'light', 'Mozilla/5.0 (Linux; Android 16; Pixel 9) AppleWebKit/537.36 Mobile Safari/537.36'],
] as const;

for (const [width, theme, userAgent] of phones) for (const enlarged of (width === 390 ? [false, true] : [false])) {
  test.describe('Live Code approvals at ' + String(width) + (enlarged ? 'px with doubled text' : 'px'), () => {
    test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', viewport: { width, height: 760 }, userAgent });
    test.beforeEach(async ({ page }) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    });

    test('review a signed patch by touch and keyboard without answering', async ({ page, watch }, info) => {
      const sent = await approval(page, 'Update the greeting', patch);
      const region = page.getByRole('region', { name: 'Needs you' });
      const summary = region.locator('summary').filter({ hasText: 'View details' });
      const source = region.locator('details pre');
      const marker = summary.locator('.chevron[aria-hidden="true"]');
      await checkInitialView(page, summary, source, enlarged);
      await expectPhoneFrame(page);
      await page.screenshot({ path: info.outputPath('closed.png'), animations: 'disabled', scale: 'css' });
      await expect(page.locator('.conversation-heading summary')).toContainText('Needs you', { timeout: 2000 });
      await expect(summary).toBeInViewport({ ratio: 0.99 });
      await reach(summary);
      await expect(summary).toHaveCSS('list-style-type', 'none');
      await expect(marker).toHaveCSS('transform', 'none');
      await summary.tap();
      await expect(source).toBeVisible();
      await expect(marker).not.toHaveCSS('transform', 'none');
      await checkPatch(source);
      expect(await region.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
      const allow = region.getByRole('button', { name: 'Allow once' });
      if (width === 320) await expect(allow).toBeInViewport({ ratio: 1 });
      await expectPhoneFrame(page);
      await page.screenshot({ path: info.outputPath('patch.png'), animations: 'disabled', scale: 'css' });
      await expandedActions(region, allow, info.outputPath('expanded-actions.png'));
      await allow.focus();
      await checkKeyboard(region, summary, info.project.name, info.outputPath('keyboard.png'));
      await summary.tap();
      await expect(source).toBeHidden();
      for (const name of ['Allow once', 'Decline']) await reach(region.getByRole('button', { name }));
      await page.screenshot({ path: info.outputPath('decisions.png'), animations: 'disabled', scale: 'css' });
      expect(sent).toEqual([]);
      expect(watch.pageErrors).toEqual([]);
    });

    for (const [name, subject, details] of [
      ['command', command, command],
      ['tool input', 'Review request', JSON.stringify({ message: '+draft <b>exact</b> and **unformatted**' })],
    ] as const) {
      test('keep ' + name + ' literal when reviewing an approval', async ({ page }) => {
        await checkLiteral(page, subject, details, enlarged);
      });
    }
  });
}

test.describe('Pending mobile Code approvals', () => {
  test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', viewport: { width: 320, height: 760 }, userAgent: phones[0][2] });

  delayedAnswers();

  test('move through mixed requests by keyboard without triggering the next action', async ({ page, watch }) => {
    const sent = await approval(page, 'Update the greeting', patch, {
      reply: Promise.resolve('recorded'), reordered: false, question: true,
    });
    const region = page.getByRole('region', { name: /Needs you/ });
    await region.getByRole('button', { name: 'Decline' }).press('Enter');
    const heading = region.getByRole('heading', { name: 'Question from the agent' });
    await expect(heading).toBeFocused({ timeout: 2000 });
    await expect(heading).toBeInViewport();
    await page.keyboard.press('Enter');
    expect(sent).toHaveLength(1);
    await region.getByRole('radio', { name: 'Latest' }).press('Space');
    await region.getByRole('button', { name: 'Send answer' }).press('Enter');
    const next = region.getByText('Review the second request', { exact: true });
    await expect(next).toBeFocused({ timeout: 2000 });
    await page.keyboard.press('Enter');
    await expect(next).toBeFocused();
    expect(sent).toHaveLength(2);
    expect(sent[1]).toMatchObject({ answer: { kind: 'question', answers: [{ key: 'review', values: [{ id: '1' }] }] } });
    expect(watch.pageErrors).toEqual([]);
  });

  test('keep decisions separate when two live requests arrive before the thread refresh', async ({ page, watch }, info) => {
    const sent = await approval(page, 'Update the greeting', patch, true);
    const header = page.locator('.conversation-heading summary');
    const region = page.getByRole('region', { name: /Needs you/ });
    await expect(header).toContainText('Needs you');
    await expect(region).toHaveAccessibleName('Needs you · 1 more');
    await region.locator('summary').tap();
    await checkPatch(region.locator('details pre'));
    await expectPhoneFrame(page);
    await region.getByRole('button', { name: 'Decline' }).press('Enter');
    await expect(region).toHaveAccessibleName('Needs you');
    await expect(region).toContainText('Review the second request');
    await expect(header).toContainText('Needs you');
    await expect(region.getByText('Review the second request', { exact: true })).toBeFocused({ timeout: 2000 });
    await expect(region.locator('details')).not.toHaveAttribute('open');
    await expect(region.locator('details pre')).toBeHidden();
    await page.keyboard.press('Enter');
    await expect(region).toContainText('Review the second request');
    await expect(page.getByRole('status').filter({ hasText: 'Previous answer' })).toBeVisible();
    await page.screenshot({ path: info.outputPath('next-request.png'), scale: 'css', animations: 'disabled' });
    expect(sent).toHaveLength(1);
    expect(sent[0]).toMatchObject({ request: '876a042a-d955-4456-9bb4-c9918ec8a0b7', answer: { decision: 'decline' } });
    await region.getByRole('button', { name: 'Decline' }).tap();
    await expect(region).toHaveCount(0);
    await expect(header).toContainText('Done');
    expect(sent).toHaveLength(2);
    expect(sent[1]).toMatchObject({ request: '876a042a-d955-4456-9bb4-c9918ec8a0b8', answer: { decision: 'decline' } });
    expect(sent[1]?.command).not.toBe(sent[0]?.command);
    expect(watch.pageErrors).toEqual([]);
  });
});

function delayedAnswers() {
  for (const outcome of ['recorded', 'refused'] as const) {
    test('preserve focus during a delayed ' + outcome + ' answer', async ({ page, watch }) => {
      let release: (() => void) | undefined;
      const queue: Queue = {
        reply: new Promise(resolve => { release = () => { resolve(outcome); }; }),
        reordered: false,
      };
      const sent = await approval(page, 'Update the greeting', patch, queue);
      const region = page.getByRole('region', { name: /Needs you/ });
      const next = region.getByText('Review the second request', { exact: true });
      try {
        await region.getByRole('button', { name: 'Decline' }).press('Enter');
        await expect.poll(() => sent.length).toBe(1);
        if (outcome === 'refused') {
          queue.reordered = true;
          await page.evaluate(() => window.dispatchEvent(new Event('online')));
          await expect(next).toBeVisible();
          await expect(next).not.toBeFocused();
        } else {
          const history = page.getByRole('button', { name: 'History', exact: true });
          await history.focus();
          await expect(history).toBeFocused();
          await history.blur();
          await expect(page.locator('body')).toBeFocused();
        }
      } finally {
        release?.();
      }
      const message = outcome === 'recorded' ? 'Previous answer' : 'refused the action';
      await expect(page.getByRole('status').filter({ hasText: message })).toBeVisible();
      await expect(next).toBeVisible();
      await expect(next).not.toBeFocused();
      await expect(region).toHaveAccessibleName(outcome === 'recorded' ? 'Needs you' : 'Needs you · 1 more');
      expect(sent).toHaveLength(1);
      expect(watch.pageErrors).toEqual([]);
    });
  }
}
