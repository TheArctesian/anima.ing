import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { onOperations } from '../../../gallery/steps';
import { DEVICE_IDS } from '../../screens';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const repository = 'registry.example.invalid/library/telemetry-collector';
const member = 'telemetry-collector-prod-worker-1';
const network = 'telemetry-production-internal-services';
const storage = {
  images: [
    { id: 'sha256:' + 'a'.repeat(64), repository, tag: '1.2.0', size: '470MB', sharedSize: '420.8MB',
      uniqueSize: '49.49MB', created: null, containerCount: 3, containers: [member] },
    { id: 'sha256:' + 'b'.repeat(64), repository: null, tag: null, size: '13.6MB', sharedSize: '0B',
      uniqueSize: '13.6MB', created: null, containerCount: 0, containers: [] },
  ],
  usage: [{ type: 'Images', totalCount: 2, activeCount: 1, size: '483.6MB', reclaimable: '13.6MB (3%)' }], volumes: [],
};
const networks = [
  { id: 'c'.repeat(64), name: network, driver: 'bridge', scope: 'local', internal: true, containers: [member, 'collector'] },
  { id: 'd'.repeat(64), name: 'frontend', driver: 'bridge', scope: 'local', internal: false, containers: [] },
];

async function installReads(page: Page, kind: 'Images' | 'Networks') {
  let release: (() => void) | undefined;
  const first = new Promise<void>(resolve => { release = resolve; });
  let reads = 0;
  const operation = kind === 'Images' ? 'ContainerStorage' : 'ContainerNetworks';
  await onOperations(page, [operation], async route => {
    expect(route.request().postDataJSON()).toMatchObject({ variables: { deviceId: DEVICE_IDS.nas } });
    reads++;
    if (reads === 1) await first;
    if (reads === 1 || reads === 3) {
      return route.fulfill({ json: { errors: [{ message: 'Inventory unavailable.', extensions: { code: 'CONFLICT' } }] } });
    }
    const data = kind === 'Images' ? { containerStorage: reads === 2 ? storage : { images: [], volumes: [], usage: [] } }
      : { containerNetworks: reads === 2 ? networks : [] };
    return route.fulfill({ json: { data } });
  });
  return { reads: () => reads, release: () => release?.() };
}

async function inspect(page: Page, panel: Locator, kind: string) {
  const table = panel.getByRole('table', { name: 'The ' + kind.toLowerCase() + ' of Docker on this device' });
  const row = table.getByRole('row').filter({ hasText: kind === 'Images' ? repository : network });
  await expect(row).toContainText(kind === 'Images' ? member + ' and 2 more' : member + ', collector');
  await expect(row).toContainText(kind === 'Images' ? '49.49MB' : 'Inside the device only');
  await expect(table).toContainText(kind === 'Images' ? 'Not used' : 'Outside too');
  await expect(table.getByRole('columnheader')).toHaveText(kind === 'Images'
    ? ['Image', 'Size', 'Only this image', 'Used by']
    : ['Network', 'Driver', 'Scope', 'Reach', 'Containers']);
  await row.evaluate(node => node.scrollIntoView({ block: 'start' }));
  await page.screenshot({ path: test.info().outputPath('inventory.png'), scale: 'css', animations: 'disabled' });
  const clipped = await panel.evaluate(node => {
    const { left, right } = node.getBoundingClientRect();
    return Array.from(node.querySelectorAll('tbody th, td, button, a, .count')).filter(el => {
      const rect = el.getBoundingClientRect();
      return rect.left < left - 1 || rect.right > right + 1 || el.scrollWidth > el.clientWidth + 1;
    }).map(el => el.textContent);
  });
  expect(clipped).toEqual([]);
  expect(await panel.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
  await expect(row.getByRole('rowheader')).toHaveCount(1);
  const labels = await row.locator('td').evaluateAll(cells => cells.map(cell => cell.dataset['label']));
  expect(labels).toEqual(kind === 'Images' ? ['Size', 'Only this image', 'Used by'] : ['Driver', 'Scope', 'Reach', 'Containers']);
  return table;
}

for (const [width, theme] of [[320, 'dark'], [390, 'light'], [800, 'light'], [1280, 'dark']] as const) {
  const phone = width < 768;
  async function activate(target: Locator) {
    if (!phone) return target.press('Enter');
    await target.evaluate(el => el.scrollIntoView({ block: 'center', inline: 'nearest' }));
    await expect(target).toBeInViewport({ ratio: 1 });
    expect(await target.evaluate(el => {
      const { top, left, right, bottom, height } = el.getBoundingClientRect();
      return height >= 44 && [left + 6, right - 6].every(x =>
        [top + 6, bottom - 6].every(y => el.contains(document.elementFromPoint(x, y))));
    })).toBe(true);
    await target.tap();
  }
  test.describe('HOST-020 inventory at ' + String(width) + ' ' + theme, () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });
    for (const kind of ['Images', 'Networks'] as const) {
      test(kind + ' retries the first read and retains rows until a successful empty refresh', async ({ page, watch }) => {
        const server = await installReads(page, kind);
        await page.addInitScript(settings => {
          localStorage.setItem('anima.theme', settings.theme);
          if (settings.width === 320) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
        }, { width, theme });
        await page.goto('/devices/' + DEVICE_IDS.nas + '?tab=containers');
        const panel = page.getByRole('region', { name: 'Containers', exact: true });
        const tab = panel.getByRole('radio', { name: kind, exact: true });
        await expect(tab).toBeVisible();
        await page.evaluate(async large => {
          if (large) document.documentElement.style.fontSize = '200%';
          await document.fonts.ready;
        }, width === 320);
        const shot = async (name: string) => page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
        await shot('choice');
        expect(server.reads()).toBe(0);
        await activate(tab);
        try {
          await expect(panel.getByRole('status')).toContainText('Reading the ' + kind.toLowerCase());
        } finally {
          server.release();
        }
        const retry = panel.getByRole('button', { name: 'Try again' });
        await expect(retry).toBeVisible();
        await retry.evaluate(node => node.scrollIntoView({ block: 'center' }));
        await shot('retry');
        await activate(retry);
        const table = await inspect(page, panel, kind);
        const refresh = panel.getByRole('button', { name: 'Refresh' });
        if (!phone) await expect(refresh).toBeFocused();
        await activate(refresh);
        await expect(panel.getByRole('alert')).toContainText('Inventory unavailable. Showing the previous results.');
        await expect(table).toBeVisible();
        await panel.getByRole('alert').evaluate(node => node.scrollIntoView({ block: 'center' }));
        await shot('stale');
        await activate(refresh);
        await expect(panel.getByRole('heading', { name: 'No ' + kind.toLowerCase() })).toBeVisible();
        await expect(panel.getByRole('alert')).toHaveCount(0);
        await expect(table).toHaveCount(0);
        await shot('empty');
        expect(server.reads()).toBe(4);
        expect(watch.pageErrors).toEqual([]);
      });
    }
  });
}

test('HOST-020: arrows preview a choice and a delayed retry leaves focus where the user moved it', async ({ page, watch }) => {
  await page.setViewportSize({ width: 800, height: 844 });
  let release: (() => void) | undefined;
  const pending = new Promise<void>(resolve => { release = resolve; });
  let reads = 0;
  await onOperations(page, ['ContainerStorage'], async route => {
    reads++;
    if (reads === 1) return route.fulfill({ json: { errors: [{ message: 'Still loading.', extensions: { code: 'CONFLICT' } }] } });
    await pending;
    return route.fulfill({ json: { data: { containerStorage: storage } } });
  });
  await page.goto('/devices/' + DEVICE_IDS.nas + '?tab=containers');
  const panel = page.getByRole('region', { name: 'Containers', exact: true });
  const images = panel.getByRole('radio', { name: 'Images' });
  const volumes = panel.getByRole('link', { name: 'Volumes in Hosting' });
  const choices = panel.getByRole('radiogroup', { name: 'What to show' });
  await choices.getByRole('radio', { name: 'Containers' }).press('ArrowRight');
  await expect(images).toBeFocused();
  await expect(images).not.toBeChecked();
  expect(reads).toBe(0);
  await page.keyboard.press('Enter');
  await expect(images).toBeChecked();
  await panel.getByRole('button', { name: 'Try again' }).press('Enter');
  try {
    await expect(panel.getByRole('status')).toContainText('Reading the images');
    await volumes.focus();
  } finally {
    release?.();
  }
  await expect(panel.getByRole('table')).toContainText(repository);
  await expect(volumes).toBeFocused();
  expect(reads).toBe(2);
  expect(watch.pageErrors).toEqual([]);
});

test('HOST-020: the last network member scrolls clear of the phone navigation at 200% text', async ({ page, watch }) => {
  await page.setViewportSize({ width: 320, height: 650 });
  await page.addInitScript(() => localStorage.setItem('anima.typeface.ui', 'opendyslexic'));
  await onOperations(page, ['ContainerNetworks'], route =>
    route.fulfill({ json: { data: { containerNetworks: networks.slice().reverse() } } }));
  await page.goto('/devices/' + DEVICE_IDS.nas + '?tab=containers');
  const panel = page.getByRole('region', { name: 'Containers', exact: true });
  await panel.getByRole('radio', { name: 'Networks' }).click();
  const last = panel.getByRole('cell', { name: new RegExp(member) });
  await expect(last).toBeVisible();
  await page.evaluate(async () => {
    document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  });
  await last.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await expect(last).toBeInViewport({ ratio: 1 });
  const bottom = await last.evaluate(node => node.getBoundingClientRect().bottom);
  const nav = page.getByRole('navigation', { name: 'Main', exact: true });
  expect(bottom).toBeLessThanOrEqual(await nav.evaluate(node => node.getBoundingClientRect().top));
  await page.screenshot({ path: test.info().outputPath('last.png'), scale: 'css', animations: 'disabled' });
  expect(watch.pageErrors).toEqual([]);
});

test('HOST-020: a resize and scroll in one frame keeps the last member above navigation', async ({ page, watch }) => {
  await page.setViewportSize({ width: 320, height: 650 });
  await page.addInitScript(() => localStorage.setItem('anima.typeface.ui', 'opendyslexic'));
  await onOperations(page, ['ContainerNetworks'], route =>
    route.fulfill({ json: { data: { containerNetworks: networks.slice().reverse() } } }));
  await page.goto('/devices/' + DEVICE_IDS.nas + '?tab=containers');
  const panel = page.getByRole('region', { name: 'Containers', exact: true });
  await panel.getByRole('radio', { name: 'Networks' }).click();
  const last = panel.getByRole('cell', { name: new RegExp(member) });
  await expect(last).toBeVisible();
  await page.evaluate(() => document.fonts.ready);
  const nav = page.getByRole('navigation', { name: 'Main', exact: true });
  await expect.poll(() => nav.evaluate(el => {
    const height = document.documentElement.style.getPropertyValue('--measured-phone-bar');
    return Number.parseFloat(height) === Math.ceil(el.getBoundingClientRect().height);
  })).toBe(true);
  // A focus scroll can run before ResizeObserver delivers the taller bar.
  const clearance = await last.evaluate(node => {
    document.documentElement.style.fontSize = '200%';
    node.scrollIntoView({ block: 'center' });
    const bar = document.getElementById('main-nav');
    if (!bar) throw new Error('Missing phone navigation');
    return bar.getBoundingClientRect().top - node.getBoundingClientRect().bottom;
  });
  expect(clearance).toBeGreaterThanOrEqual(0);
  await expect(last).toBeInViewport({ ratio: 1 });
  expect(watch.pageErrors).toEqual([]);
});
