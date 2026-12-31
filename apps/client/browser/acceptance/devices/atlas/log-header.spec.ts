import type { Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 800, height: 600 } });

// A shrinking ticker can have a zero-width box while its fixed time and severity still paint over a count.
async function clearCounts(header: Locator) {
  const hits = await header.evaluate(node => {
    const counts = node.querySelectorAll('.count');
    const blocked: string[] = [];
    for (const count of counts) {
      const box = count.getBoundingClientRect();
      for (const x of [0.1, 0.9]) for (const y of [0.2, 0.8]) {
        if (!count.contains(document.elementFromPoint(box.left + x * box.width, box.top + y * box.height))) {
          blocked.push(count.textContent);
        }
      }
    }
    const latest = node.querySelector('.ticker');
    const start = counts[0]?.getBoundingClientRect().left ?? 0;
    if (latest && getComputedStyle(latest).clipPath === 'none') {
      for (const part of latest.children) {
        if (getComputedStyle(part).clipPath === 'none' && part.getBoundingClientRect().right > start) blocked.push(part.tagName);
      }
    }
    if (node.scrollWidth > node.clientWidth) blocked.push('header');
    return blocked;
  });
  expect(hits).toEqual([]);
}

test('LOG-011: enlarged log counts stay clear of the latest event and restore the time at full width', async ({ page, watch }) => {
  await page.addInitScript(() => localStorage.setItem('anima.nav.collapsed', 'true'));
  await page.goto('/devices');
  const logs = page.getByRole('region', { name: 'Logs', exact: true });
  const header = logs.locator('header');
  const errors = header.getByRole('button', { name: '1 error', exact: true });
  const warnings = header.getByRole('button', { name: '1 warning', exact: true });
  await expect(warnings).toBeVisible();
  await page.evaluate(async () => {
    // Reproduce the compact rail independently of the shell's automatic collapse threshold.
    document.documentElement.style.setProperty('--nav-inline-size', '120px');
    document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  });
  await expect.poll(() => header.evaluate(h => h.clientWidth)).toBe(680);
  await expect(header.locator('.words')).toBeInViewport({ ratio: 1 });
  await expect(header.locator('.ticker')).toHaveAttribute('title', /win-desktop · Check recovered$/);
  await page.screenshot({ path: test.info().outputPath('enlarged.png'), scale: 'css', animations: 'disabled' });
  await header.screenshot({ path: test.info().outputPath('compact.png'), animations: 'disabled', scale: 'css' });
  await expect(errors).toBeInViewport({ ratio: 1 });
  await expect(warnings).toBeInViewport({ ratio: 1 });
  await clearCounts(header);
  await header.getByRole('button', { name: 'Live', exact: true }).press('Enter');
  const paused = header.getByRole('button', { name: 'Paused' });
  await expect(paused).toHaveAttribute('aria-pressed', 'false');
  await clearCounts(header);
  await paused.press('Tab');
  await expect(errors).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(warnings).toBeFocused();
  await page.setViewportSize({ width: 1100, height: 800 });
  await page.evaluate(() => {
    document.documentElement.style.removeProperty('--nav-inline-size');
    document.documentElement.style.removeProperty('font-size');
  });
  await expect(header.locator('time')).toHaveCSS('clip-path', 'none');
  await expect(header.locator('.words')).toContainText('Check recovered');
  await clearCounts(header);
  await header.screenshot({ path: test.info().outputPath('restored.png'), scale: 'css', animations: 'disabled' });
  const filtered = page.waitForRequest(request => request.postData()?.includes('query Events(') === true);
  await errors.press('Enter');
  expect((await filtered).postDataJSON()).toMatchObject({ variables: { filter: { severity: ['ERROR'] } } });
  await header.getByRole('button', { name: 'Expand' }).press('Enter');
  await expect(header.getByRole('button', { name: 'Collapse' })).toHaveAttribute('aria-expanded', 'true');
  expect(watch.pageErrors).toEqual([]);
});

test('LOG-011: two-digit totals with the wider typeface filter the paused summary at double text size', async ({ page, watch }) => {
  await page.addInitScript(() => {
    localStorage.setItem('anima.nav.collapsed', 'true');
    localStorage.setItem('anima.theme', 'light');
    localStorage.setItem('anima.typeface.ui', 'opendyslexic');
  });
  const rows = Array.from({ length: 100 }, (_, index) => ({
    node: {
      id: '0190a000-0000-7000-8020-' + String(index).padStart(12, '0'),
      at: new Date(Date.now() - index * 1000).toISOString(),
      severity: index % 2 ? 'ERROR' : 'WARNING', source: 'CHECK',
      message: 'Check delayed', deviceId: null, deviceName: null,
    },
  }));
  const filters: string[][] = [];
  await page.route('**/graphql', async route => {
    const body = route.request().postDataJSON() as { query?: string; variables: { filter?: { severity?: string[] } } };
    if (!body.query?.includes('query Events(')) return route.fallback();
    const selected = body.variables.filter?.severity;
    if (selected) filters.push(selected);
    const edges = selected ? rows.filter(row => selected.includes(row.node.severity)) : rows;
    return route.fulfill({ json: { data: { events: { edges, pageInfo: { hasNextPage: false, endCursor: null } } } } });
  });
  await page.goto('/devices');
  const header = page.getByRole('region', { name: 'Logs', exact: true }).locator('header');
  const errors = header.getByRole('button', { name: '50 errors' });
  const warnings = header.getByRole('button', { name: '50 warnings' });
  await expect(warnings).toBeVisible();
  await page.evaluate(async () => {
    document.documentElement.style.setProperty('--nav-inline-size', '120px');
    document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  });
  await header.getByRole('button', { name: 'Live', exact: true }).click();
  await expect(header.getByRole('button', { name: 'Paused' })).toHaveAttribute('aria-pressed', 'false');
  await header.screenshot({ path: test.info().outputPath('paused.png'), scale: 'css', animations: 'disabled' });
  await clearCounts(header);
  await expect(errors).toBeInViewport({ ratio: 1 });
  await expect(warnings).toBeInViewport({ ratio: 1 });
  await warnings.click();
  await expect.poll(() => filters).toEqual([['WARNING']]);
  await expect(errors).toHaveCount(0);
  await expect(warnings).toBeVisible();
  expect(watch.pageErrors).toEqual([]);
});
