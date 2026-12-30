import type { Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installCodeAnswers } from '../../../gallery/code-phone/answers';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../gallery/code-phone/phone-frame';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

const address = HUB_ORIGIN + '/graphql';
const prompt = 'Keep my draft while checking the lab';
const unavailable = { data: null, errors: [{ message: 'The relay is unavailable.', extensions: { code: 'UNAVAILABLE' } }] };

async function start(page: Page) {
  await page.goto('/code');
  await page.getByRole('button', { name: 'New project' }).tap();
  await page.getByLabel('Project name').fill('Clock');
  await page.getByLabel('First prompt').fill(prompt);
  await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
  await page.getByRole('button', { name: 'Start thread' }).tap();
}

async function check(page: Page, text: string, name: string) {
  const status = page.getByRole('status').filter({ hasText: text });
  await expect(status).toBeVisible();
  await status.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await expect(status).toBeInViewport({ ratio: 1 });
  expect(await status.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
  await expectPhoneFrame(page);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

for (const [width, height, theme, userAgent] of [
  [320, 568, 'dark', ANDROID], [390, 844, 'light', IPHONE], [600, 800, 'dark', ANDROID],
] as const) {
  test.describe('First prompt ' + String(width) + 'px ' + theme, () => {
    test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent, viewport: { width, height }, colorScheme: theme });
    test('a delayed first receipt preserves keyboard navigation through delivery', async ({ page, context, watch }) => {
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      let release!: () => void;
      const hold = new Promise<void>(resolve => { release = resolve; });
      const starts: string[] = [], reads: string[] = [];
      let state = 'unknown';
      await page.route(address, async route => {
        const { query, variables } = route.request().postDataJSON() as { query: string; variables: { input: { launch: string }; command: string } };
        if (query.includes('MobileRemoteStart')) {
          starts.push(variables.input.launch);
          const startAgentThread = { launch: variables.input.launch, state: 'started', binding: 'bound', thread: 'attention', firstCommand: 'first' };
          return route.fulfill({ json: { data: { startAgentThread } } });
        }
        if (!query.includes('MobileRemoteCommand')) return route.fallback();
        reads.push(variables.command);
        if (reads.length === 1) await hold;
        const agentThreadCommand = { command: variables.command, state };
        return route.fulfill({ json: state === 'unknown' ? unavailable : { data: { agentThreadCommand } } });
      });
      await start(page);
      const open = page.getByRole('link', { name: 'Open thread' });
      try {
        await expect(open).toBeVisible();
        await expect.poll(() => reads.length).toBe(1);
        await check(page, 'Checking first prompt delivery', 'checking');
      } finally { release(); }
      const retry = page.getByRole('button', { name: 'Check first prompt' });
      await expect(retry).toBeEnabled();
      await check(page, 'The hub could not confirm whether the first prompt arrived.', 'unavailable');
      expect(await retry.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
      await open.focus();
      await page.keyboard.press('Shift+Tab');
      await expect(retry).toBeFocused();
      await expect(retry).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: test.info().outputPath('retry.png'), scale: 'css', animations: 'disabled' });
      state = 'waiting';
      await page.keyboard.press('Enter');
      await check(page, 'First prompt · Waiting for the computer.', 'pending');
      await expect(open).toBeFocused();
      for (const [next, message] of [
        ['delivered', 'Sent to the computer. Waiting for its result.'],
        ['recorded', 'The computer confirmed the action.'],
      ] as const) {
        state = next;
        await page.evaluate(() => window.dispatchEvent(new Event('online')));
        await check(page, 'First prompt · ' + message, next);
        await expect(open).toBeFocused();
      }
      expect(starts).toHaveLength(1);
      expect(new Set(reads)).toEqual(new Set(['first']));
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
