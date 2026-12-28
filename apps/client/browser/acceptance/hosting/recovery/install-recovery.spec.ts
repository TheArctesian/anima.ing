import type { Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { DEVICE_IDS } from '../../screens';

const deviceId = DEVICE_IDS.gpuBox;
const running = { deviceId, applicationId: 'a1234567', id: 'pull', state: 'running', reason: null, health: null };
const failed = { deviceId, applicationId: 'b1234567', id: 'fail', state: 'failed', reason: 'no_digest', health: null };
const line = '<strong>digest</strong> ' + 'a'.repeat(80);

async function installFixture(page: Page) {
  let reads = 0;
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: { deviceId?: string; id?: string } };
    if (query.includes('query HostingApplies') && variables.deviceId === deviceId) {
      return route.fulfill({ json: { data: { applicationApplies: [running, failed] } } });
    }
    if (query.includes('query HostingApplyStatus') && variables.id === running.id) {
      return route.fulfill({ json: { data: { applicationApply: running } } });
    }
    if (!query.includes('query HostingApplyLog')) return route.fallback();
    expect(variables.id).toBe(failed.id);
    reads += 1;
    if (reads === 1) return route.fulfill({ json: { errors: [{ message: 'Log unavailable.', extensions: { code: 'CONFLICT' } }] } });
    return route.fulfill({ json: { data: { applicationApply: { id: failed.id, log: line } } } });
  });
  return () => reads;
}

for (const width of [320, 390, 1280]) {
  test.describe('Hosting install rows at ' + String(width) + 'px', () => {
    const phone = width < 768;
    test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width, height: 844 }, hasTouch: phone });

    test('HSE-025 reopen a refused log and dismiss only the failed install', async ({ page }) => {
      await page.addInitScript(size => localStorage.setItem('anima.theme', size === 390 ? 'light' : 'dark'), width);
      const readCount = await installFixture(page);
      await page.goto('/hosting');
      const active = page.locator('tr.install').filter({ hasText: running.applicationId });
      const stopped = page.locator('tr.install').filter({ hasText: failed.applicationId });
      await expect(active).toContainText('Pulling');
      await expect(active).toHaveAttribute('aria-busy', 'true');
      await expect(active.getByRole('button', { name: 'Dismiss' })).toHaveCount(0);
      await expect(stopped).toContainText('An image digest is unavailable');
      await page.evaluate(async size => {
        document.documentElement.style.fontSize = size === 320 ? '200%' : '100%';
        await document.fonts.ready;
      }, width);
      const toggle = stopped.getByRole('button', { name: 'Log' });
      const log = page.getByLabel('Log of the install of Install ' + failed.applicationId);
      await toggle.press('Enter');
      await expect(log).toHaveText('Log unavailable.');
      await toggle.press('Space');
      await expect(log).toHaveCount(0);
      await expect(toggle).toHaveAttribute('aria-expanded', 'false');
      if (phone) await toggle.tap();
      else await toggle.click();
      await expect(log).toHaveText(line);
      await expect(toggle).toHaveAttribute('aria-expanded', 'true');
      expect(readCount()).toBe(2);
      await stopped.scrollIntoViewIfNeeded();
      await page.screenshot({ path: test.info().outputPath('install.png'), scale: 'css' });
      for (const element of [active, stopped, log]) {
        expect(await element.evaluate(el => el.scrollWidth <= el.clientWidth && el.getBoundingClientRect().right <= innerWidth)).toBe(true);
      }
      if (phone) {
        const reason = stopped.locator('td.sub');
        expect(await reason.evaluate(el => el.clientWidth === el.parentElement?.clientWidth)).toBe(true);
        for (const button of await stopped.getByRole('button').all()) {
          const bounds = await button.boundingBox();
          expect(bounds?.height).toBeGreaterThanOrEqual(44);
          expect(bounds?.width).toBeGreaterThanOrEqual(44);
        }
      } else {
        const state = await page.getByRole('columnheader', { name: 'State', exact: true }).boundingBox();
        const cell = await stopped.getByRole('status').locator('..').boundingBox();
        expect(cell?.x).toBe(state?.x);
        await expect(log.locator('..')).toHaveAttribute('colspan', '6');
      }
      const dismiss = stopped.getByRole('button', { name: 'Dismiss' });
      if (phone) await dismiss.tap();
      else await dismiss.click();
      await expect(stopped).toHaveCount(0);
      await expect(log).toHaveCount(0);
      await expect(active).toContainText('Pulling');
    });
  });
}
