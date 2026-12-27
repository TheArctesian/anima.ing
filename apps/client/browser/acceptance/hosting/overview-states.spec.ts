import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { DEVICE_IDS } from '../screens';
import { readings } from './fixtures/readings';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

const states = ['loading', 'partial inventory', 'failed read', 'needs attention', 'older hub'];
for (const [width, scale] of [[320, 100], [390, 100], [600, 100], [320, 200]] as const) {
  test.describe(`HSE-019 overview at ${width}px and ${scale}%`, () => {
    for (const state of states) {
      test(state, async ({ page, watch }, info) => {
        await page.setViewportSize({ width, height: 844 });
        await page.addInitScript(dark => {
          localStorage.setItem('anima.theme', dark ? 'dark' : 'light');
          if (dark) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
        }, width === 320);
        await readings(page, 'current');
        const release = await intercept(page, state);
        await page.goto('/hosting', { waitUntil: 'domcontentloaded' });
        const overview = page.getByRole('region', { name: 'Overview', exact: true });
        const totals = overview.getByRole('link');
        const attention = state === 'needs attention';
        const older = state === 'older hub';
        const expected = attention ? '1 needs you' : state === 'partial inventory' ? 'Partial' : 'Not read';
        await page.evaluate(size => { document.documentElement.style.fontSize = String(size) + '%'; }, scale);
        if (state === 'loading') {
          await expect(totals.nth(1)).toContainText('Reading');
        } else {
          await expect(totals.nth(attention ? 0 : 1)).toContainText(expected);
          const summary = overview.locator('summary').filter({ hasText: older ? 'Hub update required' : 'to check' });
          await summary.tap();
          if (older) await expect(overview).toContainText('Container inventory on atlas');
        }
        await page.evaluate(() => document.fonts.ready);
        await page.screenshot({ path: info.outputPath('overview.png'), scale: 'css' });
        await checkLayout(overview, older, scale);
        if (state !== 'loading') {
          const action = attention ? overview.getByRole('link', { name: 'Open device' })
            : overview.getByRole('button', { name: older ? 'Try again' : 'Read again' });
          await action.evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
          await expect(action).toBeInViewport({ ratio: 0.99 });
          await expect.poll(() => action.evaluate(el => {
            const r = el.getBoundingClientRect();
            return [r.top + 1, r.bottom - 1].every(y => el.contains(document.elementFromPoint(r.left + r.width / 2, y)));
          })).toBe(true);
          if (scale === 200) await page.screenshot({ path: info.outputPath('action.png'), scale: 'css' });
        }
        release();
        if (attention) {
          await overview.getByRole('link', { name: 'Open device' }).tap();
          await expect(page).toHaveURL(new RegExp('/devices/' + DEVICE_IDS.macMini));
        } else {
          if (state !== 'loading') await overview.getByRole('button', { name: older ? 'Try again' : 'Read again' }).tap();
          await expect(totals.nth(1)).toContainText('of 1');
        }
        expect(watch.pageErrors).toEqual([]);
      });
    }
  });
}

async function intercept(page: Page, state: string) {
  let ready = false;
  let resume: () => void;
  const pending = new Promise<void>(resolve => { resume = resolve; });
  await page.route('**/graphql', async route => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: { deviceId: string } };
    if (ready) return route.fallback();
    const partial = state === 'partial inventory';
    if (query.includes('query HostingMachines') && (partial || state === 'needs attention')) {
      const machine = { id: DEVICE_IDS.gpuBox, name: 'atlas', status: 'UP', metricsSource: 'DAEMON', readings: null, ssh: { enabled: true } };
      const nodes = [machine, { ...machine, id: DEVICE_IDS.macMini, name: 'mini', status: partial ? 'UP' : 'DOWN' }];
      return route.fulfill({ json: { data: { devices: { edges: nodes.map(node => ({ node })), pageInfo: { endCursor: null, hasNextPage: false } } } } });
    }
    if (!query.includes('query Containers(')) return route.fallback();
    if (state === 'needs attention') {
      if (variables.deviceId === DEVICE_IDS.macMini) return route.fulfill({ json: { data: { containers: [] } } });
      return route.fallback();
    }
    if (state === 'loading') {
      await pending;
      return route.fallback();
    }
    if (partial && variables.deviceId !== DEVICE_IDS.macMini) return route.fallback();
    const message = state === 'older hub' ? 'Unknown field "containers" on type "Query".' : 'Machine did not respond.';
    return route.fulfill({ json: { errors: [{ message }] } });
  });
  return () => { ready = true; resume(); };
}

async function checkLayout(overview: Locator, older: boolean, scale: number) {
  if (scale === 100) {
    for (const selector of ['.title', '.value']) {
      const cells = overview.locator(selector);
      await expect(cells).toHaveCount(3);
      const tops = [];
      for (const cell of await cells.all()) tops.push(await cell.evaluate(el => el.getBoundingClientRect().top));
      expect(new Set(tops).size, selector).toBe(1);
    }
  }
  if (older) {
    const toggle = overview.getByText('Hide details', { exact: true });
    await expect(toggle).toBeVisible();
    expect(await toggle.evaluate(el => {
      const range = document.createRange();
      range.selectNodeContents(el);
      return range.getClientRects().length;
    })).toBe(1);
  }
  for (const item of await overview.locator('a, button, summary').all()) {
    if (await item.isVisible()) {
      const size = await item.evaluate(el => ({
        label: el.textContent, overflow: el.scrollWidth - el.clientWidth, height: el.getBoundingClientRect().height,
      }));
      expect(size.overflow, size.label ?? '').toBeLessThanOrEqual(0);
      expect(size.height, size.label ?? '').toBeGreaterThanOrEqual(44);
    }
  }
  expect(await overview.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
}
