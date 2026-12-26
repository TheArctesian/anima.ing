import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../test-hub';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

const stopReason = 'Live updates unavailable for west-floor-observatory-workstation-architecture-002.';
const event = (number: number) => ({
  id: '0190a000-0000-7000-8020-' + String(number).padStart(12, '0'),
  at: new Date(Date.now() - number * 1000).toISOString(),
  severity: 'WARNING', source: 'CHECK', message: 'Check ' + String(number), deviceId: null, deviceName: null,
});

async function prepare(page: Page, width: number, failure?: 'first' | 'older') {
  const reads: string[] = [];
  await page.setViewportSize({ width, height: 844 });
  await page.addInitScript(light => {
    localStorage.setItem('anima.theme', light ? 'light' : 'dark');
    localStorage.setItem('anima.typeface.ui', 'opendyslexic');
  }, width === 390 || width === 600);
  await page.route('**/graphql', async route => {
    const body = route.request().postDataJSON() as { query?: string; variables: { after?: string; filter?: { text?: string } } };
    if (!body.query?.includes('query Events(')) return route.fallback();
    const { after, filter } = body.variables;
    const key = after ?? 'first';
    const refuse = failure === key && !reads.includes(key);
    reads.push(key);
    if (refuse) {
      const message = 'Could not read ' + key + ' events for west-floor-observatory-workstation-architecture-002.';
      return route.fulfill({ json: { data: null, errors: [{ message, extensions: { code: 'CONFLICT' } }] } });
    }
    const edges = filter?.text ? [] : (after ? [3] : [1, 2]).map(number => ({ node: event(number) }));
    const hasNextPage = !after && !!edges.length;
    await route.fulfill({ json: { data: { events: { edges, pageInfo: { hasNextPage, endCursor: hasNextPage ? 'older' : null } } } } });
  });
  await page.goto('/logs');
  await page.evaluate(async enlarged => {
    if (enlarged) document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  }, width === 320 || width === 430);
  return reads;
}

async function reachable(button: Locator) {
  await button.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await expect(button).toBeInViewport({ ratio: 1 });
  await expect.poll(() => button.evaluate(node => {
    const box = node.getBoundingClientRect();
    return box.height >= 44 && [0.1, 0.9].every(x =>
      node.contains(document.elementFromPoint(box.left + box.width * x, box.top + box.height / 2)));
  })).toBe(true);
}

const list = (page: Page) => page.getByRole('list', { name: 'Log events' });
const rows = (page: Page) => list(page).locator('li.row');
const button = (page: Page, name: string) => page.getByRole('button', { name, exact: true });

for (const width of [320, 390, 430, 600]) {
  test('LOG-009: first load retry and empty search at ' + String(width) + 'px', async ({ page, watch }) => {
    const reads = await prepare(page, width, 'first');
    const retry = button(page, 'Retry');
    await expect(retry).toHaveAccessibleDescription(/Could not read first events/);
    await reachable(retry);
    await retry.press('Enter');
    await expect(rows(page)).toHaveCount(2);
    await expect(list(page)).toBeFocused();
    await expect(page.getByRole('alert')).toHaveCount(0);
    expect(reads).toEqual(['first', 'first']);
    await button(page, 'Search logs').tap();
    const input = page.getByRole('searchbox', { name: 'Search logs' });
    await input.fill('absent');
    await expect(page.getByRole('status').filter({ hasText: 'No matching events' })).toBeVisible();
    await expect(rows(page)).toHaveCount(0);
    await expect(button(page, 'Load older')).toHaveCount(0);
    await page.screenshot({ path: test.info().outputPath('empty-query.png'), scale: 'css', animations: 'disabled' });
    await input.press('Escape');
    await expect(rows(page)).toHaveCount(2);
    expect(watch.pageErrors).toEqual([]);
  });

  test('LOG-009: older page retry keeps loaded rows at ' + String(width) + 'px', async ({ page, watch }) => {
    const reads = await prepare(page, width, 'older');
    await button(page, 'Load older').tap();
    const retry = button(page, 'Retry older events');
    await expect(retry).toHaveAccessibleDescription(/Could not read older events/);
    await expect(rows(page)).toHaveCount(2);
    await reachable(retry);
    await page.screenshot({ path: test.info().outputPath('older-error.png'), scale: 'css', animations: 'disabled' });
    expect(await retry.evaluate(node => {
      const text = document.createRange();
      text.selectNodeContents(node);
      return text.getClientRects().length;
    })).toBeLessThanOrEqual(2);
    await retry.press('Enter');
    await expect(rows(page)).toHaveCount(3);
    await expect(list(page)).toBeFocused();
    await expect(rows(page).last()).toContainText('Check 3');
    await expect(page.getByRole('alert')).toHaveCount(0);
    await expect(retry).toHaveCount(0);
    expect(reads).toEqual(['first', 'older', 'older']);
    expect(watch.pageErrors).toEqual([]);
  });

  test('LOG-010: interrupt, reconnect and end live logs at ' + String(width) + 'px', async ({ page, hub, watch }) => {
    const reads = await prepare(page, width);
    const subscriptions = () => hub.recording.where({ channel: 'graphql-socket', operation: 'EventAdded' }).length;
    await expect(rows(page)).toHaveCount(2);
    await expect.poll(subscriptions).toBe(1);
    expect(hub.endSubscription('EventAdded', stopReason)).toBe(1);
    const notice = page.getByRole('status').filter({ hasText: 'Live logs stopped' });
    await expect(notice).toContainText(stopReason);
    await expect(notice).toHaveCSS('opacity', '1');
    const retry = button(page, 'Reconnect live logs');
    await reachable(retry);
    await page.screenshot({ path: test.info().outputPath('live-error.png'), scale: 'css', animations: 'disabled' });
    await retry.tap();
    await expect.poll(subscriptions).toBe(2);
    await expect(notice).toHaveCount(0);
    await expect(list(page)).toBeFocused();
    expect(hub.push('EventAdded', { eventAdded: event(0) })).toBe(1);
    await expect(rows(page)).toHaveCount(3);
    await expect(rows(page).first()).toContainText('Check 0');
    expect(hub.endSubscription('EventAdded')).toBe(1);
    await expect(notice).toContainText('The hub ended the event stream.');
    await retry.press('Enter');
    await expect.poll(subscriptions).toBe(3);
    await expect(notice).toHaveCount(0);
    await expect(rows(page)).toHaveCount(3);
    expect(reads).toEqual(['first']);
    expect(watch.pageErrors).toEqual([]);
  });
}
