import type { Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { HUB_ORIGIN } from '../../../synthetic/access';

test.use({ signedIn: true, reducedMotion: 'reduce', hasTouch: true });

async function tryBusySignOut(leave: Locator) {
  await leave.tap();
  await expect(leave).toHaveAttribute('aria-busy', 'true');
  await leave.focus();
  await expect(leave).toBeFocused();
  await leave.press('Enter');
}

const username = 'operations-west-night-shift-supervisors@example.test';
for (const [width, theme] of [[320, 'dark'], [390, 'light'], [600, 'dark']] as const) {
  test(`SET-002: phone account shows the complete identity and recovers a failed sign out at ${width}px`, async ({ page, watch }) => {
    await page.setViewportSize({ width, height: width === 600 ? 390 : 740 });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/devices');
    const settings = page.getByRole('link', { name: 'Settings', exact: true });
    await expect(settings).toBeVisible();
    let release!: () => void;
    const read = new Promise<void>(resolve => { release = resolve; });
    let refuse!: () => void;
    const firstLogout = new Promise<void>(resolve => { refuse = resolve; });
    let logouts = 0;
    await page.route(`${HUB_ORIGIN}/graphql`, async route => {
      const query = route.request().postData() ?? '';
      if (query.includes('query Me ')) {
        await read;
        return route.fulfill({ json: { data: { me: { id: 'operator', username, totpEnabled: width !== 390 } } } });
      }
      if (query.includes('mutation Logout ')) {
        logouts++;
        if (logouts === 1) await firstLogout;
        if (logouts === 1) return route.fulfill({ json: { errors: [{ message: 'Busy', extensions: { code: 'INTERNAL' } }] } });
      }
      return route.fallback();
    });
    await settings.tap();
    const leave = page.getByRole('button', { name: 'Sign out', exact: true });
    await expect(leave).toBeVisible();
    if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    const pending = page.getByRole('status').filter({ hasText: 'Loading account' });
    await expect(pending).toBeVisible();
    await page.screenshot({ path: test.info().outputPath('pending.png') });
    release();
    const name = page.getByText(username, { exact: true });
    await expect(name).toBeVisible();
    await expect(pending).toHaveCount(0);
    const factor = page.getByText('Two-factor', { exact: true }).locator('..').getByText(width === 390 ? 'Off' : 'On', { exact: true });
    await expect(factor).toBeVisible();
    await page.evaluate(() => document.fonts.ready);
    await page.screenshot({ path: test.info().outputPath('identity.png') });
    for (const field of [name, factor]) {
      expect(await field.evaluate(el => el.parentElement && el.parentElement.scrollWidth <= el.parentElement.clientWidth)).toBe(true);
    }
    expect(await leave.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
    await tryBusySignOut(leave);
    await expect.poll(() => logouts).toBe(1);
    refuse();
    const error = page.getByRole('alert').filter({ hasText: 'this browser may still be signed in' });
    await expect(error).toBeVisible();
    await expect(leave).toHaveAttribute('aria-busy', 'false');
    await error.scrollIntoViewIfNeeded();
    await page.screenshot({ path: test.info().outputPath('unconfirmed.png') });
    await leave.focus();
    await leave.press('Enter');
    await expect(page).toHaveURL(/\/sign-in/);
    expect(logouts).toBe(2);
    expect(watch.pageErrors).toEqual([]);
  });
}

for (const [width, theme, enlarged] of [[320, 'dark', false], [320, 'dark', true], [390, 'light', false], [600, 'dark', false]] as const) {
  test(`SET-002: an unavailable account read leaves a clear message and the way out${width === 320 && !enlarged ? '' : ' at ' + String(width) + 'px'}`, async ({ page, watch }) => {
    await page.setViewportSize({ width, height: width === 600 ? 390 : 640 });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/devices');
    const settings = page.getByRole('link', { name: 'Settings', exact: true });
    await expect(settings).toBeVisible();
    await page.route(`${HUB_ORIGIN}/graphql`, async route => {
      if (!route.request().postData()?.includes('query Me ')) return route.fallback();
      await route.fulfill({ json: { errors: [{ message: 'Busy', extensions: { code: 'INTERNAL' } }] } });
    });
    await settings.tap();
    if (enlarged) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    await expect(page.getByRole('alert').filter({ hasText: "Can't read who is signed in" })).toBeVisible();
    await expect(page.getByText('Loading account…')).toHaveCount(0);
    await expect(page.getByText('Two-factor', { exact: true })).toHaveCount(0);
    const leave = page.getByRole('button', { name: 'Sign out', exact: true });
    await expect(leave).toBeEnabled();
    await leave.focus();
    await expect(leave).toBeFocused();
    await expect(leave).toBeInViewport({ ratio: 0.99 });
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(width);
    await page.screenshot({ path: test.info().outputPath('unavailable.png') });
    expect(watch.pageErrors).toEqual([]);
  });
}
