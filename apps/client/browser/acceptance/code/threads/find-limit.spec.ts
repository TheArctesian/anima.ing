import { expect, test, type BrowserContext, type Locator } from '@playwright/test';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';

const thread = '0190f000-0000-7000-8000-000000000072';
const title = 'Review release checks';

async function install(context: BrowserContext) {
  await installDesktopShell(context, {
    rows: [], threads: {},
    running: [{ id: thread, title, program: 'codex', folder: '/work/release',
      state: 'idle', mode: 'ask', started: '@-1', open: [] }],
    listings: [{ thread, title, started_by_anima: true, pinned: true }],
    updates: [
      { thread, seq: 1, change: 'prompt', text: 'Check release notes', source: 'person' },
      { thread, seq: 2, change: 'said', event: { kind: 'message', text: 'build '.repeat(1001) + 'finished', parent: null } },
      { thread, seq: 3, change: 'said', event: { kind: 'turn_ended', outcome: 'completed', source_turn: 'review-complete' } },
    ],
  });
  await (await installSyntheticHub(context)).signIn();
}

async function checkTouchControls(bar: Locator): Promise<void> {
  const count = bar.locator('[aria-live]');
  expect(await count.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
  for (const button of await bar.getByRole('button').all()) {
    await expect(button).toBeInViewport({ ratio: 1 });
    const box = await button.boundingBox();
    expect(box?.height).toBeGreaterThanOrEqual(44);
    expect(box?.width).toBeGreaterThanOrEqual(44);
  }
}

for (const width of [320, 390, 1280]) {
  test.describe('Thread search at ' + String(width) + 'px', () => {
    const phone = width < 400;
    test.use({ viewport: { width, height: 844 }, hasTouch: phone, reducedMotion: 'reduce' });

    test('DS-10: clear a capped result and recover from an empty search', async ({ context, page }, info) => {
      await install(context);
      await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), phone ? 'dark' : 'light');
      await page.goto(HUB_ORIGIN + '/code');
      if (phone) await page.getByRole('button', { name: /Toggle the thread list/ }).tap();
      const row = page.getByRole('button', { name: /^Codex Pinned\. Review release checks/ });
      if (phone) await row.tap();
      else await row.press('Enter');
      await expect(page.getByText('Check release notes', { exact: true })).toBeVisible();
      const draft = page.getByRole('textbox', { name: /^Message/ });
      await draft.fill('Keep this draft');
      await page.getByRole('button', { name: 'Find in thread', exact: true }).click();
      const bar = page.getByRole('search', { name: 'Find in thread' });
      const input = bar.getByRole('searchbox');
      await expect(input).toBeFocused();
      if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
      if (phone) {
        await page.screenshot({ path: info.outputPath('idle.png'), animations: 'disabled' });
        expect((await input.boundingBox())?.width).toBeGreaterThan(90);
      }
      await input.fill('build');
      await expect(bar).toContainText('1/1000+');
      await input.press('Shift+Enter');
      await expect(bar).toContainText('1000/1000+');
      await page.screenshot({ path: info.outputPath('limit.png'), animations: 'disabled' });
      expect(await bar.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
      expect((await input.boundingBox())?.width).toBeGreaterThan(90);
      const next = bar.getByRole('button', { name: 'Next match' });
      if (phone) {
        await checkTouchControls(bar);
        await next.tap();
      } else await input.press('Enter');
      await expect(bar).toContainText('1/1000+');
      await input.fill('absent');
      await expect(bar).toContainText('0/0');
      await expect(next).toBeDisabled();
      await expect.poll(() => page.evaluate(() => CSS.highlights.has('code-find-current'))).toBe(false);
      await input.clear();
      await expect(bar).toHaveText('');
      await input.fill('finished');
      await expect(bar).toContainText('1/1');
      await expect(next).toBeEnabled();
      await expect.poll(() => page.evaluate(() => {
        const range = CSS.highlights.get('code-find-current')?.values().next().value;
        const frame = document.querySelector('[data-code-conversation]')?.getBoundingClientRect();
        if (!(range instanceof Range) || !frame) return '';
        const match = range.getBoundingClientRect();
        return match.top >= frame.top && match.bottom <= frame.bottom ? range.toString() : 'obscured';
      })).toBe('finished');
      await page.screenshot({ path: info.outputPath('recovered.png'), animations: 'disabled' });
      await input.press('Escape');
      await expect(bar).toBeHidden();
      await expect(draft).toBeVisible();
      await expect(draft).toHaveText('Keep this draft');
    });
  });
}
