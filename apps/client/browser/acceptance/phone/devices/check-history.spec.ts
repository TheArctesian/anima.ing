import type { Locator, Page } from '@playwright/test';
import { ANDROID, IPHONE, expectPhoneFrame } from '../../../gallery/code-phone/phone-frame';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';

const checkId = '0190a000-0000-7000-8013-000000000001';
const failure = 'The hub could not read its database.';

async function historyAfterRetry(page: Page) {
  const requested: string[] = [];
  const edges = Array.from({ length: 50 }, (_, index) => ({
    node: {
      at: new Date(Date.UTC(2026, 11, 17, 4, 0) - index * 60_000).toISOString(),
      status: index === 1 ? 'DOWN' : 'UP',
      responseTimeMs: index === 1 ? null : 24 + (index % 9) * 3,
      message: index === 1 ? 'Timed out' : null,
    },
  }));
  await onOperations(page, ['CheckHeartbeats'], async route => {
    const { variables } = route.request().postDataJSON() as { variables: { id: string } };
    requested.push(variables.id);
    const heartbeats = { edges, pageInfo: { hasNextPage: false, endCursor: null } };
    const json = requested.length === 1
      ? { data: null, errors: [{ message: failure, extensions: { code: 'INTERNAL' } }] }
      : { data: { check: { id: checkId, heartbeats } } };
    await route.fulfill({ contentType: 'application/graphql-response+json', json });
  });
  return requested;
}

async function reveal(target: Locator) {
  await target.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  expect(await target.evaluate(node => Math.min(node.clientWidth, node.getBoundingClientRect().height))).toBeGreaterThanOrEqual(44);
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect.poll(() => target.evaluate(node => {
    const box = node.getBoundingClientRect();
    const nav = document.querySelector('#main-nav')?.getBoundingClientRect();
    return !!nav && box.bottom <= nav.top && node.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2));
  })).toBe(true);
}

async function verifyResponses(history: Locator) {
  const bar = history.getByRole('img', { name: '50 heartbeats, latest up', exact: true });
  await expect(bar).toBeVisible();
  await expect(bar.locator('.cell.down')).toHaveCount(1);
  const chart = history.getByRole('img', { name: /^Response time of the last 50 heartbeats, latest 24 ms,/ });
  await expect(chart).toBeInViewport({ ratio: 1 });
  // The missing response breaks the series before the isolated latest reading.
  await expect(history.locator('svg.lines polyline')).toBeVisible();
  await expect(history.locator('svg.lines path.sample')).toHaveCount(1);
  const beats = history.locator('ol').getByRole('listitem');
  await expect(beats).toHaveCount(50);
  await expect(beats.first()).toContainText('24 ms');
  await expect(beats.nth(1)).toContainText('Down');
  await expect(beats.nth(1)).toContainText('Timed out');
  const list = history.locator('ol');
  expect(await list.evaluate(node => node.scrollWidth - node.clientWidth)).toBeLessThanOrEqual(1);
  await expect(beats.nth(1).getByText('Timed out')).toBeInViewport({ ratio: 1 });
  await expect(beats.nth(1).locator('.ms')).toHaveText('—');
  const message = beats.nth(1).getByText('Timed out');
  expect(await message.evaluate(node => {
    const text = document.createRange();
    text.selectNodeContents(node);
    const lines = text.getClientRects();
    const rect = lines[0];
    return lines.length === 1 && !!rect && node.contains(document.elementFromPoint(rect.x + rect.width / 2, rect.y + rect.height / 2));
  })).toBe(true);
}

for (const [width, height, theme, userAgent] of [[320, 740, 'dark', ANDROID], [390, 844, 'light', IPHONE]] as const) {
  test.describe('Phone device checks at ' + String(width) + 'px', () => {
    test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent, viewport: { width, height } });

    test('retry heartbeat history and distinguish a missed response from zero latency', async ({ page, hub, watch }, info) => {
      const calls = await historyAfterRetry(page);
      const capture = (name: string) => page.screenshot({ path: info.outputPath(name), animations: 'disabled', scale: 'css' });
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/devices/' + DEVICE_IDS.gpuBox + '?tab=checks');
      const panel = page.locator('#device-panel-checks');
      const list = panel.getByRole('list', { name: 'Checks' });
      const toggle = list.getByRole('button', { name: 'Container ollama', exact: true });
      const history = panel.getByRole('region', { name: 'Heartbeat history of Container ollama' });
      await expect(toggle).toHaveAttribute('aria-expanded', 'false');
      await expect(list.getByText('Docker', { exact: true })).toBeVisible();
      await expectPhoneFrame(page);
      await page.evaluate(() => document.fonts.ready);
      await reveal(toggle);
      await capture('checks.png');
      await toggle.tap();
      await expect(toggle).toHaveAttribute('aria-expanded', 'true');
      await expect(history.getByRole('alert')).toContainText(failure);
      await expect(history.getByRole('img')).toHaveCount(0);
      const retry = history.getByRole('button', { name: 'Retry' });
      await reveal(retry);
      await capture('history-error.png');
      await retry.tap();
      await expect(history.getByRole('alert')).toHaveCount(0);
      await expect(history.locator('ol')).toBeVisible();
      await history.evaluate(node => node.scrollIntoView({ block: 'start', behavior: 'instant' }));
      await capture('history-recovered.png');
      await verifyResponses(history);
      const close = history.getByRole('button', { name: 'Close' });
      await reveal(close);
      await close.tap();
      await expect(history).toHaveCount(0);
      await expect(toggle).toHaveAttribute('aria-expanded', 'false');
      expect(calls).toEqual([checkId, checkId]);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
