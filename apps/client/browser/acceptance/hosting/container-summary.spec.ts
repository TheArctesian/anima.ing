import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { DEVICE_IDS } from '../screens';
import { HUB_ORIGIN } from '../../synthetic/access';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const machine = '/hosting/machines/' + DEVICE_IDS.gpuBox;
const volume = '/hosting/storage/' + DEVICE_IDS.gpuBox + '/volume?volume=ollama-data';

async function checkPhoneRecovery(page: Page, retry: Locator): Promise<void> {
  const bar = page.getByRole('navigation', { name: 'Main', exact: true });
  const checkRetry = async () => {
    const bounds = await retry.evaluate(el => {
      const { height, top, bottom, left, right } = el.getBoundingClientRect();
      const clear = [left + 8, right - 8].every(x =>
        [top + 8, bottom - 8].every(y => el.contains(document.elementFromPoint(x, y))));
      return { height, top, bottom, clear };
    });
    expect(bounds.height).toBeGreaterThanOrEqual(44);
    expect(bounds.top).toBeGreaterThanOrEqual(0);
    expect(bounds.bottom).toBeLessThanOrEqual(await bar.evaluate(el => el.getBoundingClientRect().top));
    expect(bounds.clear).toBe(true);
  };
  await checkRetry();
  await retry.scrollIntoViewIfNeeded();
  await checkRetry();
  const picker = page.getByRole('combobox', { name: 'Hosting section' });
  expect(await picker.evaluate((el: HTMLSelectElement) => {
    const style = getComputedStyle(el);
    const context = document.createElement('canvas').getContext('2d');
    if (!context) return false;
    context.font = style.fontWeight + ' ' + style.fontSize + ' ' + style.fontFamily;
    const text = el.selectedOptions[0]?.label ?? '';
    const room = el.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
    return text === 'Machines' && context.measureText(text).width <= room;
  })).toBe(true);
}

for (const [width, scale] of [[320, 200], [390, 100], [1280, 100]] as const) {
  test.describe('H79 container inventory at ' + String(width) + 'px', () => {
    const phone = width < 768;
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });

    test('recover the exact consumer from Storage without reading operator detail', async ({ page, hub, watch }) => {
      await page.addInitScript(size => {
        localStorage.setItem('anima.theme', size === 390 ? 'light' : 'dark');
        if (size === 320) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
      }, width);
      let reads = 0;
      await page.route(HUB_ORIGIN + '/graphql', async route => {
        const wire = route.request().postDataJSON() as { query: string; variables: unknown };
        if (!wire.query.includes('query ContainerInventorySummary')) return route.fallback();
        expect(wire.variables).toEqual({ deviceId: DEVICE_IDS.gpuBox });
        reads += 1;
        if (reads > 1) return route.fallback();
        return route.fulfill({ json: { errors: [{ message: 'Inventory temporarily unavailable.', extensions: { code: 'CONFLICT' } }] } });
      });
      await page.goto(volume);
      const consumer = page.getByRole('region', { name: 'Volume details' }).getByRole('link', { name: 'ollama', exact: true });
      await expect(consumer).toHaveAttribute('href', new RegExp(machine + '/containers/[a-f0-9]{64}$'));
      const path = await consumer.getAttribute('href');
      await consumer.click();
      const panel = page.getByRole('region', { name: 'Container inventory summary' });
      const retry = panel.getByRole('button', { name: 'Try again' });
      await expect(panel.getByRole('alert')).toContainText('Inventory temporarily unavailable.');
      await page.evaluate(async size => {
        document.documentElement.style.fontSize = String(size) + '%';
        await document.fonts.ready;
      }, scale);
      if (phone) await checkPhoneRecovery(page, retry);
      await page.screenshot({ path: test.info().outputPath('error.png'), scale: 'css' });
      if (phone) await retry.tap();
      else await retry.press('Enter');
      await expect(panel.getByRole('heading', { name: 'ollama', exact: true })).toBeVisible();
      await expect(panel.getByRole('alert')).toHaveCount(0);
      await expect(panel).toContainText('Unhealthy');
      await expect(panel).toContainText('127.0.0.1:11434->11434/tcp');
      const back = panel.getByRole('link', { name: 'Back to machine' });
      if (!phone) await expect(back).toBeFocused();
      const details = panel.locator('summary');
      if (phone) await details.tap();
      else await details.press('Enter');
      await expect(panel.locator('details dl')).toContainText(path?.split('/').at(-1) ?? 'missing ID');
      await expect(panel.locator('details dl')).toContainText('Unassigned');
      await page.screenshot({ path: test.info().outputPath('recovered.png'), scale: 'css' });
      const issues = await panel.evaluate(root => Array.from(root.querySelectorAll('a, summary, dd, dt, h2, h3, p, li')).flatMap(el => {
        const box = el.getBoundingClientRect();
        const small = innerWidth < 768 && el.matches('a, summary') && box.height < 44;
        return small || box.left < 0 || box.right > innerWidth || el.scrollWidth > el.clientWidth + 1 ? [el.tagName] : [];
      }));
      expect(issues).toEqual([]);
      await back.click();
      await expect(page).toHaveURL(new RegExp(machine + '$'));
      expect(reads).toBe(2);
      expect(hub.recording.where({ operation: 'ContainerDetail' })).toHaveLength(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

test('H79 incomplete IDs never read inventory and a missing container never falls back to another row', async ({ page, hub }) => {
  const path = machine + '/containers/';
  await page.goto(path + 'abcdef');
  const panel = page.getByRole('region', { name: 'Container inventory summary' });
  await expect(panel.getByRole('alert')).toContainText('Use the exact device and container IDs');
  await expect(panel.getByRole('button', { name: 'Try again' })).toHaveCount(0);
  expect(hub.recording.where({ operation: 'ContainerInventorySummary' })).toHaveLength(0);
  await page.goto(path + 'a'.repeat(64));
  await expect(panel).toContainText('No matching container on this device.');
  await expect(panel).not.toContainText('ollama');
  expect(hub.recording.where({ operation: 'ContainerInventorySummary' })).toHaveLength(1);
  expect(hub.recording.where({ operation: 'ContainerDetail' })).toHaveLength(0);
});

test('H79 a pending summary opens only the matching managed container and keeps missing observations explicit', async ({ page, hub, watch }) => {
  const id = 'b'.repeat(64);
  const managed = '0190a000-0000-7000-8002-000000000005';
  let resume!: () => void;
  const pending = new Promise<void>(resolve => { resume = resolve; });
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const wire = route.request().postDataJSON() as { query: string };
    if (!wire.query.includes('query ContainerInventorySummary')) return route.fallback();
    await pending;
    const report = {
      containerId: id, name: 'jobs', image: 'example/jobs:1', ports: [], createdAt: null,
      managedApplicationId: managed, observedState: 'RESTARTING', observedHealth: 'NONE',
    };
    return route.fulfill({ json: { data: { containers: [
      { ...report, containerId: 'a'.repeat(64), name: 'other' }, report,
    ] } } });
  });
  await page.goto(machine + '/containers/' + id.toUpperCase());
  const panel = page.getByRole('region', { name: 'Container inventory summary' });
  try {
    await expect(panel.getByRole('status')).toHaveText('Reading the container inventory…');
    await expect(panel.locator('details')).toHaveCount(0);
  } finally {
    resume();
  }
  await expect(panel.getByRole('heading', { name: 'jobs', exact: true })).toBeVisible();
  await expect(panel).toContainText('Restarting');
  await expect(panel).toContainText('None reported');
  await expect(panel).toContainText('Unknown');
  await expect(panel).toContainText('No ports reported.');
  await panel.locator('summary').press('Enter');
  await expect(panel.locator('details dl')).toContainText(managed);
  await page.screenshot({ path: test.info().outputPath('managed.png'), scale: 'css' });
  expect(hub.recording.where({ operation: 'ContainerDetail' })).toHaveLength(0);
  expect(watch.pageErrors).toEqual([]);
});
