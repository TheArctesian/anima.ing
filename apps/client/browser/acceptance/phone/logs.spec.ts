import type { Page } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { DEVICE_IDS } from '../screens';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

const device = 'west-floor-observatory-workstation-architecture-002';
const detail = 'Storage warning ' + 'boundary'.repeat(21) + ' remaining space is low.';
interface Filter { text?: string; severity?: string[]; source?: string[] }

async function events(page: Page) {
  const requests: Filter[] = [];
  const all = Array.from({ length: 104 }, (_, index) => ({
    node: {
      id: '0190a000-0000-7000-8020-' + String(index).padStart(12, '0'),
      at: new Date(Date.now() - index * 1000).toISOString(),
      severity: ['WARNING', 'ERROR', 'INFO'][index % 3], source: index === 5 ? 'ACCESS' : 'CHECK',
      message: index === 0 ? detail : 'Check ' + String(index), deviceId: DEVICE_IDS.gpuBox, deviceName: device,
    },
  }));
  await page.route('**/graphql', async route => {
    const body = route.request().postDataJSON() as { query?: string; variables: { filter: Filter; after?: string } };
    if (!body.query?.includes('query Events(')) return route.fallback();
    const { filter, after } = body.variables;
    requests.push(filter);
    const found = all.filter(({ node }) =>
      (!filter.text || node.message.includes(filter.text)) &&
      (!filter.severity || filter.severity.includes(node.severity ?? '')) &&
      (!filter.source || filter.source.includes(node.source)));
    const edges = after ? found.slice(100) : found.slice(0, 100);
    const hasNextPage = !after && found.length > 100;
    await route.fulfill({ json: { data: { events: { edges, pageInfo: { hasNextPage, endCursor: hasNextPage ? 'next' : null } } } } });
  });
  return requests;
}

const rows = (page: Page) => page.getByRole('list', { name: 'Log events' }).locator('li.row');
const search = (page: Page) => page.getByRole('searchbox', { name: 'Search logs' });
const toggle = (page: Page) => page.getByRole('button', { name: 'Search logs', exact: true });

async function open(page: Page, width: number) {
  const requests = await events(page);
  await page.setViewportSize({ width, height: 844 });
  await page.addInitScript(light => {
    localStorage.setItem('anima.theme', light ? 'light' : 'dark');
    localStorage.setItem('anima.typeface.ui', 'opendyslexic');
  }, width === 390 || width === 600);
  await page.goto('/logs');
  await expect(rows(page)).toHaveCount(100);
  await page.evaluate(async enlarged => {
    if (enlarged) document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  }, width === 320 || width === 430);
  return requests;
}

for (const width of [320, 390, 430, 600]) {
  test('MOB-013: read long messages and page through logs at ' + String(width) + 'px', async ({ page, watch }) => {
    await open(page, width);
    const first = rows(page).first();
    await page.screenshot({ path: test.info().outputPath('logs.png'), animations: 'disabled', scale: 'css' });
    expect(await first.evaluate(node => {
      const box = (selector: string) => {
        const element = node.querySelector(selector);
        if (!element) throw new Error('Missing ' + selector);
        return element.getBoundingClientRect();
      };
      const time = box('time');
      const severity = box('.severity');
      return Math.max(time.right, severity.right) <= innerWidth &&
        (time.right <= severity.left || time.bottom <= severity.top);
    })).toBe(true);
    const link = first.getByRole('link', { name: device });
    await expect(link).toBeInViewport({ ratio: 0.99 });
    const message = first.getByRole('button');
    await expect(message).toHaveAccessibleName('Show more');
    await expect(message).toHaveAccessibleDescription(detail);
    await expect(rows(page).nth(1).getByRole('button')).toHaveCount(0);
    await expect(message).toHaveAttribute('aria-expanded', 'false');
    await message.tap();
    await expect(message).toHaveAttribute('aria-expanded', 'true');
    await expect(message).toHaveAccessibleName('Show less');
    expect(await message.evaluate(node => node.scrollHeight <= node.clientHeight + 1 && node.scrollWidth <= node.clientWidth + 1)).toBe(true);
    await message.press('Escape');
    await expect(message).toBeFocused();
    await expect(message).toHaveAttribute('aria-expanded', 'false');
    const load = page.getByRole('button', { name: 'Load older' });
    await load.tap();
    await expect(rows(page)).toHaveCount(104);
    await expect(rows(page).last()).toContainText('Check 103');
    await expect(load).toHaveCount(0);
    expect(watch.pageErrors).toEqual([]);
  });

  test('LOG-011: dismiss search and keep an applied query through resize at ' + String(width) + 'px', async ({ page, watch }) => {
    const requests = await open(page, width);
    await toggle(page).tap();
    await expect(search(page)).toBeFocused();
    await search(page).fill('stale');
    await toggle(page).press('Enter');
    await toggle(page).press('Enter');
    await expect(search(page)).toHaveValue('', { timeout: 1500 });
    await search(page).fill('Storage');
    await expect(rows(page)).toHaveCount(1);
    await page.setViewportSize({ width: 1280, height: 900 });
    await expect(page.getByRole('searchbox', { name: 'Find an event' })).toHaveValue('Storage');
    await page.setViewportSize({ width, height: 844 });
    await expect(search(page)).toHaveValue('Storage');
    await search(page).press('Escape');
    await expect(toggle(page)).toBeFocused();
    await expect(search(page)).toHaveCount(0);
    await expect(rows(page)).toHaveCount(100);
    expect(requests.at(-1)?.text).toBeUndefined();
    expect(watch.pageErrors).toEqual([]);
  });

  test('LOG-009: use every phone filter with enlarged text at ' + String(width) + 'px', async ({ page, watch }) => {
    await open(page, width);
    const group = page.getByRole('group', { name: 'Show', exact: true });
    for (const [name, count] of [['Errors', 35], ['Warnings', 35], ['Info', 34], ['Audit', 1], ['All', 100]] as const) {
      const button = group.getByRole('button', { name, exact: true });
      await button.tap();
      await expect(button).toHaveAttribute('aria-pressed', 'true');
      expect(await button.evaluate(node => node.scrollHeight <= node.clientHeight + 1)).toBe(true);
      await expect(rows(page)).toHaveCount(count);
    }
    expect(watch.pageErrors).toEqual([]);
  });
}

test('LOG-009: touch Errors without a swipe and tab through filters at 320px with double text', async ({ page, watch }, info) => {
  await open(page, 320);
  const group = page.getByRole('group', { name: 'Show', exact: true });
  const chip = (name: string) => group.getByRole('button', { name, exact: true });
  const errors = chip('Errors');
  await page.screenshot({ path: info.outputPath('filters.png'), scale: 'css', animations: 'disabled' });
  await expect(errors).toBeInViewport({ ratio: 0.99, timeout: 1500 });
  const box = await errors.boundingBox();
  if (!box) throw new Error('Missing Errors filter');
  expect(box.height).toBeGreaterThanOrEqual(44);
  await page.touchscreen.tap(box.x + box.width / 2, box.y + box.height / 2);
  await expect(errors).toHaveAttribute('aria-pressed', 'true');
  await expect(rows(page)).toHaveCount(35);
  await chip('All').focus();
  for (const name of ['Errors', 'Warnings', 'Info', 'Audit']) {
    await page.keyboard.press('Tab');
    await expect(chip(name)).toBeFocused();
    await expect(chip(name)).toBeInViewport({ ratio: 0.99 });
    expect(await chip(name).evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
  }
  await page.keyboard.press('Enter');
  await expect(rows(page)).toHaveCount(1);
  await expect(chip('Audit')).toHaveAttribute('aria-pressed', 'true');
  await page.screenshot({ path: info.outputPath('audit.png'), scale: 'css', animations: 'disabled' });
  await page.keyboard.press('Tab');
  await expect(toggle(page)).toBeFocused();
  await toggle(page).tap();
  await expect(search(page)).toBeFocused();
  await search(page).press('Escape');
  await expect(toggle(page)).toBeFocused();
  await expect(chip('Audit')).toHaveAttribute('aria-pressed', 'true');
  expect(watch.pageErrors).toEqual([]);
});
