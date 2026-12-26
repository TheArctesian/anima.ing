import { expect, test, type Locator, type Page } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

const woke = '0190f000-0000-7000-8000-000000000082';
const sleeping = '0190f000-0000-7000-8000-000000000083';
const seenKey = 'anima.threads.seen';
const scheduled = 'Check deployment status';
const ready = 'Review release notes for server maintenance';

async function install(page: Page): Promise<void> {
  const threads = [{ id: woke, title: ready }, { id: sleeping, title: scheduled }];
  await installDesktopShell(page.context(), {
    rows: [], threads: {},
    running: threads.map(row => ({ ...row, program: 'codex', folder: '/work/release', state: 'idle', mode: 'ask', started: '@-60', open: [] })),
    listings: threads.map(({ id, title }) => ({
      thread: id, title, started_by_anima: true, pinned: false, archived: false, removed: false,
      ...(id === woke ? { woke_at: '@-10' } : { snoozed_at: '@-5', snoozed_until: '@120' }),
    })),
    updates: [{ thread: woke, seq: 1, change: 'prompt', text: 'Check in later', source: 'person' }],
  });
  await (await installSyntheticHub(page.context())).signIn();
}

function failOnce(key: string): void {
  const save = Storage.prototype.setItem;
  Storage.prototype.setItem = function (name, value) {
    if (name === key && this === localStorage) {
      Storage.prototype.setItem = save;
      Reflect.set(window, '__seenFailed', true);
      throw new DOMException('Storage unavailable', 'QuotaExceededError');
    }
    save.call(this, name, value);
  };
}

async function openList(page: Page, touch: boolean): Promise<Locator> {
  const toggle = page.getByRole('button', { name: /Toggle the thread list/u });
  if (touch && await toggle.getAttribute('aria-pressed') !== 'true') await toggle.tap();
  const list = page.getByRole('complementary', { name: 'Threads of this computer' });
  await expect(list.getByRole('button', { name: new RegExp(ready) })).toBeInViewport();
  return list;
}

async function press(control: Locator, touch: boolean): Promise<void> {
  if (touch) {
    await expect(control).toBeInViewport();
    expect((await control.boundingBox())?.height).toBeGreaterThanOrEqual(44);
    await control.tap();
  } else await control.press('Enter');
}

async function shelf(list: Locator, touch: boolean, screenshot?: string): Promise<void> {
  const toggle = list.getByRole('button', { name: /^Snoozed/u });
  const row = list.getByRole('button', { name: new RegExp(scheduled) });
  await expect(toggle).toHaveAttribute('aria-expanded', 'false');
  await expect(row).toHaveCount(0);
  await press(toggle, touch);
  await expect(toggle).toHaveAttribute('aria-expanded', 'true');
  await expect(row).toBeInViewport();
  await expect(row).toHaveAccessibleName(/Wakes in/u);
  if (screenshot) await list.page().screenshot({ path: screenshot, animations: 'disabled' });
  if (touch) expect((await row.boundingBox())?.height).toBeGreaterThanOrEqual(44);
  await press(toggle, touch);
  await expect(row).toHaveCount(0);
}

for (const viewport of [{ width: 1280, height: 800 }, { width: 390, height: 844 }, { width: 320, height: 680 }]) {
  const touch = viewport.width < 640;
  test.describe(`Code inbox at ${String(viewport.width)}px`, () => {
    test.use({ viewport, hasTouch: touch });
    for (const theme of ['dark', 'light']) {
      test(`dismiss Woke, recover a missed write and keep Snoozed independent in ${theme}`, async ({ page }, info) => {
        await install(page);
        await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
        await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
        await page.goto(`${HUB_ORIGIN}/code`);
        const list = await openList(page, touch);
        const dismiss = list.getByRole('button', { name: 'Dismiss Woke notification' });
        const row = list.getByRole('button', { name: new RegExp(ready) });
        await expect(dismiss).toBeInViewport({ ratio: 1 });
        await shelf(list, touch, info.outputPath('snoozed.png'));
        const title = await row.getByText(ready, { exact: true }).boundingBox();
        const wake = await dismiss.boundingBox();
        if (!title || !wake) throw new Error('Missing thread title or wake indicator');
        expect(title.x + title.width).toBeLessThanOrEqual(wake.x);
        await page.screenshot({ path: info.outputPath('woke.png'), animations: 'disabled' });
        await page.evaluate(failOnce, seenKey);
        await press(dismiss, touch);
        await expect(dismiss).toHaveCount(0);
        expect(await page.evaluate(() => Reflect.get(window, '__seenFailed'))).toBe(true);
        if (!touch) await expect(row).toBeFocused();
        await expect(page.getByText('Check in later')).toHaveCount(0);
        await page.reload();
        await openList(page, touch);
        await expect(dismiss).toBeInViewport();
        await press(dismiss, touch);
        await expect(dismiss).toHaveCount(0);
        if (!touch) await expect(row).toBeFocused();
        await expect(row).not.toHaveAccessibleName(/Woke/u);
        await expect(page.getByText('Check in later')).toHaveCount(0);
        await page.reload();
        await openList(page, touch);
        await expect(dismiss).toHaveCount(0);
        await shelf(list, touch);
        await page.screenshot({ path: info.outputPath('seen.png'), animations: 'disabled' });
      });
    }
  });
}
