import type { Page } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { activityFixture } from '../../gallery/hosting/applications/fixtures/activity';
import { HUB_ORIGIN } from '../../synthetic/access';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

async function failFirstLimitedRead(page: Page): Promise<string[]> {
  const requests: string[] = [];
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query } = route.request().postDataJSON() as { query: string };
    if (!query.includes('HostingApplicationWork')) return route.fallback();
    if (query.includes('includeBack')) {
      requests.push('full');
      const message = 'Unknown argument "includeBack" on field "applicationWork" of type "Query".';
      return route.fulfill({ status: 400, json: { errors: [{ message }] } });
    }
    requests.push('limited');
    if (requests.length === 2) {
      return route.fulfill({ json: { errors: [{ message: 'History unavailable', extensions: { code: 'CONFLICT' } }] } });
    }
    const nodes = [{
      id: 'failed', kind: 'UPDATE', state: 'FAILED', reason: 'limit_disk', actorName: 'Sam',
      queuedAt: '2026-12-15T12:03:00Z', endedAt: '2026-12-15T12:05:00Z',
    }];
    await route.fulfill({ json: { data: { applicationWork: { nodes, pageInfo: { hasNextPage: false } } } } });
  });
  return requests;
}

for (const width of [320, 1280]) {
  test('HOST-036: retry a failed limited history read at ' + String(width) + 'px', async ({ page, watch }) => {
    const phone = width === 320;
    await page.setViewportSize({ width, height: 844 });
    await page.addInitScript(narrow => {
      localStorage.setItem('anima.theme', narrow ? 'dark' : 'light');
      if (narrow) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
    }, phone);
    await activityFixture(page);
    await page.goto('/hosting');
    const activate = async (name: string) => {
      const button = page.getByRole('button', { name, exact: true });
      if (phone) await button.tap();
      else await button.press('Enter');
    };
    if (phone) {
      await activate('mosaic on atlas');
      await activate('Full details');
      await expect(page.getByRole('button', { name: 'Overview', exact: true })).toHaveAttribute('aria-pressed', 'true');
    }
    const requests = await failFirstLimitedRead(page);
    if (phone) await activate('Activity');
    else await activate('mosaic on atlas');
    const history = page.getByRole('region', { name: 'Application history' });
    const consent = 'Read history without rollbacks';
    await activate(consent);
    await expect(history.getByRole('alert')).toBeVisible();
    await expect(history).toBeFocused();
    await activate('Read again');
    await expect(history.getByRole('button', { name: consent })).toBeVisible();
    expect(requests).toEqual(['full', 'limited', 'full']);
    await activate(consent);
    await expect(history).toBeFocused();
    await expect(history.getByRole('alert')).toHaveCount(0);
    await expect(history).toContainText('History excludes rollbacks on this Hub.');
    const row = history.getByRole('listitem');
    await expect(row).toContainText('Failed');
    await expect(row).toContainText('limit_disk');
    await expect(row).toContainText('Sam');
    expect(requests).toEqual(['full', 'limited', 'full', 'limited']);
    await page.evaluate(() => document.fonts.ready);
    await page.screenshot({ path: test.info().outputPath('limited.png'), animations: 'disabled', scale: 'css' });
    await expect.poll(() => row.evaluate(item => {
      const box = item.getBoundingClientRect();
      const x = box.left + box.width / 2;
      return [box.top + 1, box.bottom - 1].every(y => item.contains(document.elementFromPoint(x, y)));
    })).toBe(true);
    expect(await history.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
    expect(watch.pageErrors).toEqual([]);
  });
}
