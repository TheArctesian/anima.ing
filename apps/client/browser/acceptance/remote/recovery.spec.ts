import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { HUB_ORIGIN } from '../../synthetic/access';

test.use({ signedIn: true });

async function prepareClipboard(page: Page, theme: string) {
  await page.addInitScript(choice => {
    localStorage.setItem('anima.theme', choice);
    if (innerWidth === 320) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
    const copies: string[] = [];
    Reflect.set(window, '__details', copies);
    Object.defineProperty(navigator, 'clipboard', { configurable: true, value: {
      writeText: async (value: string) => {
        copies.push(value);
        if (copies.length === 1) throw new Error('Clipboard unavailable');
      },
    } });
  }, theme);
}

async function useAction(target: Locator, touch: boolean) {
  await target.scrollIntoViewIfNeeded();
  await expect(target).toBeInViewport({ ratio: 1 });
  expect(await target.evaluate(node => {
    const rect = node.getBoundingClientRect();
    return node.scrollWidth <= node.clientWidth && [rect.top + 2, rect.bottom - 2].every(y =>
      node.contains(document.elementFromPoint(rect.left + rect.width / 2, y)));
  })).toBe(true);
  if (touch) {
    expect((await target.boundingBox())?.height).toBeGreaterThanOrEqual(44);
    await target.tap();
  } else {
    await target.focus();
    await expect(target).toBeFocused();
    await target.press('Enter');
  }
}

for (const [width, height, theme] of [[320, 568, 'dark'], [390, 844, 'light'], [568, 320, 'light'], [1280, 800, 'dark']] as const) {
  const touch = width < 768;
  test.describe('RA-007 VNC recovery at ' + String(width) + 'px ' + theme, () => {
    test.use({ viewport: { width, height }, hasTouch: touch, reducedMotion: touch ? 'reduce' : 'no-preference' });
    test('copy a safe reason after failure and reconnect once', async ({ page, watch, hub }, info) => {
      let refused = false;
      await page.route(HUB_ORIGIN + '/graphql', async route => {
        const { query } = route.request().postDataJSON() as { query: string };
        if (refused || !query.includes('mutation StartSession')) return route.fallback();
        refused = true;
        await route.fulfill({ json: { errors: [{ message: 'synthetic-private-reason', extensions: { code: 'CONFLICT' } }] } });
      });
      await prepareClipboard(page, theme);
      await page.goto('/devices');
      const connect = page.getByRole('button', { name: 'VNC to mac-mini' });
      await expect(connect).toBeVisible();
      if (touch) await connect.tap();
      else await connect.click();
      const session = page.getByRole('region', { name: 'VNC session on mac-mini' });
      const retry = session.getByRole('button', { name: 'Reconnect', exact: true });
      await expect(retry).toBeEnabled();
      expect(refused).toBe(true);
      if (width === 320 || width === 568) await page.evaluate(async () => {
        document.documentElement.style.fontSize = '200%';
        await document.fonts.ready;
      });
      await expect(session).toContainText('Stopped at Request');
      await expect(session).toContainText('Could not open the session. The hub refused it: check the VNC settings, then run the connection test.');
      await page.screenshot({ path: info.outputPath('initial.png'), animations: 'disabled', scale: 'css' });
      await expect(session).not.toContainText('synthetic-private-reason');
      const copy = session.getByRole('button', { name: 'Copy details' });
      await expect(copy).toBeVisible();
      await copy.scrollIntoViewIfNeeded();
      await page.screenshot({ path: info.outputPath('ended.png'), animations: 'disabled', scale: 'css' });
      const panel = session.locator('.stage .panel');
      expect(await panel.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
      await useAction(copy, touch);
      const failed = session.getByRole('button', { name: 'Could not copy' });
      await expect(failed).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: info.outputPath('denied.png'), animations: 'disabled', scale: 'css' });
      await useAction(failed, touch);
      await expect(session.getByRole('button', { name: 'Copied' })).toBeVisible();
      const copies = await page.evaluate(() => Reflect.get(window, '__details') as string[]);
      expect(copies).toHaveLength(2);
      for (const text of copies) {
        expect(text).toContain('Protocol: VNC');
        expect(text).toContain('Opened: No');
        expect(text).not.toMatch(/synthetic-private-reason|mac-mini/u);
      }
      await useAction(retry, touch);
      await expect(session.locator('[data-display] canvas').first()).toBeVisible();
      await expect(retry).toHaveCount(0);
      expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(1);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
