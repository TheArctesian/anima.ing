import type { Page, Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

async function fullPage(page: Page, pages = 1) {
  const selected: string[][] = [];
  const events = Array.from({ length: 100 * pages }, (_, i) => ({
    node: {
      id: '0190a000-0000-7000-8020-' + String(i).padStart(12, '0'),
      at: new Date(Date.now() - i * 1000).toISOString(),
      severity: i % 2 === 0 ? 'WARNING' : 'ERROR', source: 'CHECK',
      message: 'Check ' + String(i), deviceId: null, deviceName: null,
    },
  }));
  await page.route('**/graphql', async route => {
    const body = route.request().postDataJSON() as { query?: string; variables: { after?: string; filter?: { severity?: string[] } } };
    if (!body.query?.includes('query Events(')) return route.fallback();
    const severity = body.variables.filter?.severity;
    if (severity) selected.push(severity);
    const available = severity ? events.filter(e => severity.includes(e.node.severity)) : events;
    const start = body.variables.after ? 100 : 0;
    const edges = available.slice(start, start + 100);
    const hasNextPage = available.length > start + 100;
    await route.fulfill({ json: { data: { events: { edges, pageInfo: { hasNextPage, endCursor: hasNextPage ? 'older' : null } } } } });
  });
  return selected;
}

async function checkTarget(button: Locator) {
  await expect(button).toBeInViewport({ ratio: 1, timeout: 2500 });
  const misses = await button.evaluate(node => {
    const box = node.getBoundingClientRect();
    const blocked: string[] = [];
    for (const x of [0.1, 0.9]) for (const y of [0.2, 0.8]) {
      const top = document.elementFromPoint(box.left + box.width * x, box.top + box.height * y);
      if (!node.contains(top)) blocked.push(top?.outerHTML.slice(0, 120) ?? 'off screen');
    }
    return blocked;
  });
  expect(misses, await button.innerText()).toEqual([]);
}

for (const width of [800, 1024, 1280]) {
  test.describe('DS-09: map logs at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 900 } });

    test('a full page of errors and warnings stays usable while paused at 200% text', async ({ page, watch }) => {
      const selections = await fullPage(page);
      await page.addInitScript(() => {
        localStorage.setItem('anima.typeface.ui', 'opendyslexic');
        localStorage.setItem('anima.theme', 'dark');
      });
      await page.goto('/devices');
      const logs = page.getByRole('region', { name: 'Logs', exact: true });
      const errors = logs.getByRole('button', { name: '50 errors', exact: true });
      const warnings = logs.getByRole('button', { name: '50 warnings', exact: true });
      await expect(warnings).toBeVisible();
      await page.evaluate(async () => {
        document.documentElement.style.fontSize = '200%';
        await document.fonts.ready;
      });
      const live = logs.getByRole('button', { name: 'Live', exact: true });
      await checkTarget(live);
      await live.click();
      const paused = logs.getByRole('button', { name: 'Paused', exact: true });
      await expect(paused).toHaveAttribute('aria-pressed', 'false');
      await page.screenshot({ path: test.info().outputPath('paused.png'), animations: 'disabled', scale: 'css' });
      for (const control of [logs.getByRole('button', { name: 'Expand' }), logs.getByRole('link', { name: 'Logs' }), paused, errors, warnings]) {
        await checkTarget(control);
      }
      await warnings.click();
      await expect.poll(() => selections).toEqual([['WARNING']]);
      await expect(errors).toHaveCount(0);
      await expect(warnings).toBeVisible();
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

for (const width of [800, 1024, 1280]) {
  test('DS-09: three-digit log totals at 200% text at ' + String(width) + 'px', async ({ page, watch }) => {
    await page.setViewportSize({ width, height: 900 });
    const selections = await fullPage(page, 2);
    await page.addInitScript(() => {
      localStorage.setItem('anima.typeface.ui', 'opendyslexic');
      localStorage.setItem('anima.theme', 'dark');
    });
    await page.goto('/devices');
    const logs = page.getByRole('region', { name: 'Logs', exact: true });
    await logs.getByRole('button', { name: 'Expand' }).click();
    const older = logs.getByRole('button', { name: 'Load older' });
    await older.evaluate(node => node.scrollIntoView({ block: 'center' }));
    await page.screenshot({ path: test.info().outputPath('page.png'), animations: 'disabled', scale: 'css' });
    await checkTarget(older);
    const separator = logs.getByRole('separator', { name: 'Resize logs panel' });
    await separator.press('End');
    await older.evaluate(node => node.scrollIntoView({ block: 'center' }));
    await checkTarget(older);
    await separator.press('ArrowDown');
    await older.evaluate(node => node.scrollIntoView({ block: 'center' }));
    await checkTarget(older);
    await older.click();
    const errors = logs.getByRole('button', { name: '100 errors', exact: true });
    const warnings = logs.getByRole('button', { name: '100 warnings', exact: true });
    await expect(warnings).toBeVisible();
    await page.evaluate(async () => {
      document.documentElement.style.fontSize = '200%';
      await document.fonts.ready;
    });
    await logs.getByRole('button', { name: 'Live', exact: true }).click();
    await logs.getByRole('button', { name: 'Collapse' }).click();
    const paused = logs.getByRole('button', { name: 'Paused', exact: true });
    await expect(paused).toHaveAttribute('aria-pressed', 'false');
    await page.screenshot({ path: test.info().outputPath('hundreds.png'), animations: 'disabled', scale: 'css' });
    for (const button of [logs.getByRole('button', { name: 'Expand' }), paused, errors, warnings]) {
      await checkTarget(button);
      expect(await button.evaluate(node => node.scrollWidth - node.clientWidth), await button.innerText()).toBeLessThanOrEqual(1);
    }
    await errors.press('Enter');
    await expect.poll(() => selections).toEqual([['ERROR']]);
    await expect(warnings).toHaveCount(0);
    await expect(errors).toBeVisible();
    expect(watch.pageErrors).toEqual([]);
  });
}

test('DS-09: a pointer drag reveals events before release and scrolling back reaches filters', async ({ page, watch }) => {
  await page.setViewportSize({ width: 1024, height: 740 });
  await fullPage(page);
  await page.goto('/devices');
  const panel = page.getByRole('region', { name: 'Logs', exact: true });
  const edge = panel.getByRole('separator');
  await expect(edge).toBeVisible();
  const box = await edge.boundingBox();
  if (!box) throw new Error('Missing logs handle');
  const x = box.x + box.width / 2;
  await page.mouse.move(x, box.y + box.height / 2);
  await page.mouse.down();
  try {
    await page.mouse.move(x, box.y - 350, { steps: 8 });
    await expect(panel.getByText('Check 0', { exact: true })).toBeInViewport({ ratio: 1 });
  } finally {
    await page.mouse.up();
  }
  await edge.press('Home');
  await edge.press('ArrowUp');
  await page.evaluate(async () => {
    document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  });
  const list = panel.getByRole('region', { name: 'Log list' });
  const content = panel.locator('.content');
  await content.evaluate(node => { node.scrollTop = node.scrollHeight; });
  await expect.poll(() => content.evaluate(node => node.scrollTop)).toBeGreaterThan(0);
  await list.hover();
  await page.mouse.wheel(0, -900);
  await expect.poll(() => content.evaluate(node => node.scrollTop)).toBe(0);
  await expect(panel.getByRole('group', { name: 'Log filters' })).toBeInViewport();
  expect(watch.pageErrors).toEqual([]);
});
