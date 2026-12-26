import type { Page } from '@playwright/test';
import { expect, test } from '../test-hub';
import { DEVICE_IDS } from './screens';

// R-096: content that arrives late does not push what is already shown.

const API_DELAY_MS = 400;
const SETTLE_MS = 1500;
const WIDTH = 1280;
const FIRST_PASS_HEIGHT = 720;
const CLS_LIMIT = 0.01;

/** `tall` sizes the viewport to the page: the engine counts only shifts inside the viewport, and a taller one dilutes the score. */
const PAGES = [
  { name: 'the device list', path: '/devices', shown: { role: 'link', name: 'mac-studio' } },
  { name: 'a device detail page', path: `/devices/${DEVICE_IDS.gpuBox}`, shown: { role: 'heading', name: 'gpu-box' } },
  { name: 'the API keys of Settings', path: '/settings#settings-api-keys', shown: { role: 'button', name: 'Revoke metrics-scrape' }, tall: true },
  { name: 'the check defaults of Settings', path: '/settings#settings-check-defaults', shown: { role: 'heading', name: 'Default check settings' }, enabled: 'Check every', tall: true },
  { name: 'the notifications of Settings', path: '/settings#settings-notifications', shown: { role: 'heading', name: 'Expiry and default template' }, tall: true },
] as const;

type Shown = (typeof PAGES)[number]['shown'];

const SHIFT = 'animaLayoutShift';

test.use({ signedIn: true });

async function watchLayoutShift(page: Page): Promise<void> {
  await page.addInitScript((key) => {
    Reflect.set(window, key, 0);
    new PerformanceObserver((list) => {
      for (const entry of list.getEntries()) {
        const shift = entry as PerformanceEntry & { hadRecentInput: boolean; value: number };
        if (!shift.hadRecentInput) Reflect.set(window, key, (Reflect.get(window, key) as number) + shift.value);
      }
    }).observe({ type: 'layout-shift', buffered: true });
  }, SHIFT);
}

async function slowGraphql(page: Page): Promise<void> {
  await page.route(
    (url) => url.pathname === '/graphql',
    async (route) => {
      if (route.request().method() === 'POST') await new Promise((done) => setTimeout(done, API_DELAY_MS));
      await route.fallback();
    },
  );
}

async function settle(page: Page, entry: { shown: Shown; enabled?: string }): Promise<void> {
  const { shown, enabled } = entry;
  await expect(page.getByRole(shown.role, { name: shown.name, exact: true })).toBeVisible();
  if (enabled !== undefined) await expect(page.getByLabel(enabled, { exact: true })).toBeEnabled();
  await page.waitForTimeout(SETTLE_MS);
}

async function headingTops(page: Page): Promise<Record<string, number>> {
  return page.evaluate(() => Object.fromEntries([...document.querySelectorAll('h2')].map((h) => [h.textContent, Math.round(h.getBoundingClientRect().top + scrollY)])));
}

// Firefox and WebKit do not expose layout-shift entries. Check geometry in all three engines.
async function frame(page: Page) {
  return page.locator('main[data-shell-shift]').evaluate(main => {
    const box = main.getBoundingClientRect();
    return { x: Math.round(box.x + scrollX), y: Math.round(box.y + scrollY), width: Math.round(box.width) };
  });
}

async function layoutShiftOf(page: Page, chromium: boolean, entry: { path: string; shown: Shown; enabled?: string; tall: boolean }): Promise<string[]> {
  if (entry.tall) {
    await page.setViewportSize({ width: WIDTH, height: FIRST_PASS_HEIGHT });
    await slowGraphql(page);
    await page.goto(entry.path);
    await settle(page, entry);
    const height = await page.evaluate(() => document.documentElement.scrollHeight);
    await page.setViewportSize({ width: WIDTH, height });
    // A second visit to an address with a fragment moves inside the page; only a new document loads the data again.
    await page.goto('about:blank');
  } else {
    await slowGraphql(page);
  }
  if (chromium) await watchLayoutShift(page);
  await page.goto(entry.path);
  const first = await headingTops(page);
  const initial = await frame(page);
  expect(initial.width).toBeGreaterThan(0);
  await settle(page, entry);
  const last = await headingTops(page);
  expect(await frame(page)).toEqual(initial);
  return Object.keys(first).filter((heading) => first[heading] !== last[heading]);
}

for (const entry of PAGES) {
  const { name, path, shown } = entry;
  const enabled = 'enabled' in entry ? entry.enabled : undefined;
  const tall = 'tall' in entry && entry.tall;
  test(`R-096: ${name} keeps its position while its data arrives late`, async ({ page, browserName }) => {
    const moved = await layoutShiftOf(page, browserName === 'chromium', { path, shown, enabled, tall });
    if (browserName === 'chromium') {
      const shift = await page.evaluate((key) => Reflect.get(window, key) as number, SHIFT);
      expect(shift).toBeLessThanOrEqual(CLS_LIMIT);
    }
    expect(moved).toEqual([]);
  });
}

test('R-096: the check sees a block that arrives late and pushes content', async ({ page, browserName }) => {
  const chromium = browserName === 'chromium';
  if (chromium) await watchLayoutShift(page);
  await page.goto('/devices');
  await expect(page.getByRole('link', { name: 'mac-studio', exact: true })).toBeVisible();
  const initial = await frame(page);
  await page.evaluate(() => {
    const block = document.createElement('div');
    block.style.cssText = 'block-size: 200px';
    block.textContent = 'late block';
    document.body.prepend(block);
  });
  await page.waitForTimeout(SETTLE_MS);
  expect((await frame(page)).y - initial.y).toBeGreaterThanOrEqual(200);
  if (chromium) expect(await page.evaluate((key) => Reflect.get(window, key) as number, SHIFT)).toBeGreaterThan(CLS_LIMIT);
});
