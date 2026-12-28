import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';
import { input, machine, removal } from './recovery.fixture';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const current = {
  applicationId: input.applicationId, deviceId: DEVICE_IDS.gpuBox,
  name: 'mosaic-' + 'n'.repeat(48) + '.example.invalid', id: '0190a000-0000-7000-8002-0000000000f2',
};
const foreign = { ...current, applicationId: 'other', id: 'foreign-id', name: 'foreign.example.invalid' };
const stale = { ...current, id: 'stale-id', name: 'stale.example.invalid' };
const fresh = { ...current, id: 'fresh-id', name: 'fresh.example.invalid' };

async function scopedRoutes(page: Page) {
  const fixture = await removal(page);
  fixture.release();
  let calls = 0;
  let release: (() => void) | undefined;
  const pending = new Promise<void>(resolve => { release = resolve; });
  await onOperations(page, ['HostingRemovalRoutes'], async route => {
    const read = ++calls;
    if (read === 2) await pending;
    const applicationRoutes = read === 1 ? [current, foreign] : read === 2 ? [stale] : [fresh];
    await route.fulfill({ headers: { 'x-impact-read': String(read) }, json: { data: { applicationRoutes } } });
  });
  return { calls: () => calls, release: () => release?.(), requests: fixture.requests };
}

async function checkIdentifier(dialog: Locator) {
  const id = dialog.getByText(current.id, { exact: true });
  await expect(id).toHaveAttribute('title', current.id);
  const row = dialog.getByRole('listitem').filter({ hasText: current.name });
  await expect(dialog).toHaveCSS('opacity', '1');
  const warning = dialog.getByText(/This route list is incomplete/);
  await warning.evaluate(el => el.parentElement?.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(warning).toBeInViewport({ ratio: 1 });
  await expect(id).toBeInViewport({ ratio: 1 });
  expect(await row.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
  await expect(dialog).not.toContainText(foreign.name);
  await expect(dialog).not.toContainText(foreign.id);
  await expect(dialog).toContainText('This route list is incomplete.');
  await dialog.page().screenshot({ path: test.info().outputPath('incomplete.png'), scale: 'css' });
}

for (const width of [320, 800]) {
  const phone = width === 320;
  test.describe('H59 route scope at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });
    test('a delayed route read cannot replace the reopened impact review', async ({ page, watch }) => {
      const fixture = await scopedRoutes(page);
      await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), phone ? 'dark' : 'light');
      await page.goto(machine);
      const open = page.getByRole('button', { name: 'Remove mosaic' }).filter({ hasText: /^Remove$/ });
      await expect(open).toBeVisible();
      if (phone) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
      const activate = (button: Locator) => phone ? button.tap() : button.press('Enter');
      await activate(open);
      const dialog = page.getByRole('dialog', { name: 'Remove mosaic' });
      const retry = dialog.getByRole('button', { name: 'Read impact again' });
      await expect(dialog.getByRole('alert')).toContainText('could not read the removal impact');
      await activate(retry);
      await checkIdentifier(dialog);
      const cancel = dialog.getByRole('button', { name: 'Cancel' });
      try {
        await activate(retry);
        await expect.poll(fixture.calls).toBe(2);
        await expect(dialog).toContainText('Reading route references.');
        await expect(dialog).not.toContainText(current.name);
        await activate(cancel);
        await expect(dialog).toHaveCount(0);
        await activate(open);
        await expect(dialog).toContainText(fresh.name);
        const previous = page.waitForResponse(response => response.headers()['x-impact-read'] === '2');
        fixture.release();
        await (await previous).finished();
      } finally {
        fixture.release();
      }
      await page.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
      await expect(dialog).toContainText(fresh.name);
      await expect(dialog).not.toContainText(stale.name);
      await expect(dialog).not.toContainText('This route list is incomplete.');
      await expect(retry).toHaveCount(0);
      await expect(cancel).toBeFocused();
      await expect(dialog).toHaveCSS('opacity', '1');
      await dialog.getByText(fresh.id).evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
      await page.screenshot({ path: test.info().outputPath('fresh.png'), scale: 'css' });
      await expect(dialog.getByRole('button', { name: 'Remove mosaic' })).toBeDisabled();
      await activate(cancel);
      await expect(dialog).toHaveCount(0);
      expect(fixture.calls()).toBe(3);
      expect(fixture.requests).toEqual([]);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
