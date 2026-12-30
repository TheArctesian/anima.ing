import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';

// These are component examples at /specimen, never evidence of live Hosting operations.
// Use VITE_ANIMA_SPECIMEN=1 for both the isolated build and the browser invocation.
test.use({ signedIn: true, reducedMotion: 'reduce' });

async function centre(target: Locator) {
  await target.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(target).toBeInViewport({ ratio: 1 });
}

async function shot(target: Locator, name: string) {
  await expect(target).toBeInViewport({ ratio: 1 });
  await target.page().screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function moveTabs(lane: Locator) {
  const tabs = lane.getByRole('tablist', { name: 'Specimen tabs' });
  const checks = tabs.getByRole('tab', { name: /^Checks/ });
  const settings = tabs.getByRole('tab', { name: 'Settings', exact: true });
  await expect(tabs.getByRole('tab')).toHaveCount(5);
  await centre(lane.getByRole('heading', { name: 'Containers', exact: true }));
  await expect(checks).toHaveAttribute('aria-selected', 'true');
  await checks.press('End');
  await expect(settings).toBeFocused();
  await expect(settings).toHaveAttribute('aria-selected', 'false');
  await expect(checks).toHaveAttribute('aria-selected', 'true');
  await lane.page().keyboard.press('Enter');
  await expect(settings).toHaveAttribute('aria-selected', 'true');
  await expect(settings).toHaveAttribute('tabindex', '0');
  await expect(checks).toHaveAttribute('tabindex', '-1');
  await shot(settings, 'specimen-tabs');
  const facts = lane.getByRole('region', { name: 'Device facts' });
  const key = facts.getByText(/^SHA256:/);
  await centre(facts);
  await expect(key).toHaveText(/^SHA256:[0-9a-f]+$/u);
  expect(await key.evaluate(node => {
    const box = node.getBoundingClientRect();
    return box.left >= 0 && box.right <= innerWidth && node.scrollWidth <= node.clientWidth;
  })).toBe(true);
  await shot(facts, 'specimen-facts');
}

async function checkBadges(lane: Locator) {
  const list = lane.getByRole('list').filter({ hasText: 'All checks paused' });
  await centre(list);
  const badges = list.locator('[data-device-id^="specimen-"]');
  await expect(badges).toHaveText(['Maintenance', 'Down', 'Warning', 'Degraded', 'Up', 'Unknown']);
  const rows = list.getByRole('listitem');
  await expect(rows.filter({ hasText: 'printer' })).toContainText('In a maintenance window. ping is down');
  await expect(rows.filter({ hasText: 'router' })).toContainText('SSH host key changed');
  await expect(rows.filter({ hasText: 'camera' })).toContainText('All checks paused');
  await shot(list, 'specimen-precedence');
}

async function checkTables(lane: Locator) {
  const grouped = lane.getByRole('table', { name: 'Events, comfortable rows, grouped by day' });
  const dense = lane.getByRole('table', { name: 'Events, dense rows' });
  await centre(lane.getByRole('heading', { name: 'Events, dense', exact: true }));
  const message = 'TLS certificate nas.home.arpa expires in 6 days and the chain served by the device is incomplete';
  for (const table of [grouped, dense]) {
    await expect(table.getByRole('columnheader')).toHaveCount(7);
    const cell = table.getByRole('cell', { name: message, exact: true });
    await expect(cell).toHaveAttribute('title', message);
    await expect(cell).toHaveCSS('text-overflow', 'ellipsis');
    await expect(table.getByRole('cell', { name: 'Info', exact: true })).toHaveCount(2);
    await expect(table).toBeInViewport({ ratio: 1 });
    expect(await table.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
  }
  expect(await grouped.locator('th[scope="rowgroup"]').count()).toBeGreaterThanOrEqual(3);
  await expect(dense.locator('th[scope="rowgroup"]')).toHaveCount(0);
  const height = (table: Locator) => table.getByRole('cell', { name: 'Error' }).evaluate(node => node.getBoundingClientRect().height);
  expect(await height(dense)).toBeLessThan(await height(grouped));
  await shot(dense, 'specimen-events');
}

async function retry(lane: Locator) {
  const loading = lane.getByRole('status', { name: 'Loading devices' });
  const alert = lane.getByRole('alert').filter({ hasText: 'Devices did not load.' });
  const button = alert.getByRole('button', { name: 'Try again' });
  await centre(button);
  await expect(lane.getByRole('heading', { name: 'No devices yet' })).toBeInViewport();
  await expect(loading).toHaveAttribute('aria-busy', 'true');
  await expect(lane.getByText('Tried again 0 times.')).toBeVisible();
  await button.press('Enter');
  await expect(lane.getByText(/^Tried again 1 times?\.$/u)).toBeVisible();
  await lane.page().keyboard.press('Space');
  await expect(lane.getByText('Tried again 2 times.')).toBeInViewport({ ratio: 1 });
  await expect(button).toBeFocused();
  await shot(button, 'specimen-retry');
  const notices = lane.getByRole('region', { name: 'Notification settings' });
  await centre(notices);
  await expect(notices.getByRole('status')).toHaveCount(3);
  await expect(notices.getByRole('alert')).toContainText('The hub could not reach smtp.example.org on port 587.');
  await shot(notices, 'specimen-notices');
}

async function checkMaterials(lane: Locator) {
  const panel = lane.locator('.material-panel').filter({ hasText: 'Side panel' });
  await centre(panel);
  const samples = [
    ['chrome', 'Navigation bar', '--surface-base'],
    ['panel', 'Side panel', '--surface-raised'],
    ['overlay', 'Menu, popover, tip', '--surface-overlay'],
  ] as const;
  for (const [kind, label] of samples) {
    await expect(lane.locator('.material-' + kind).filter({ hasText: label })).toBeInViewport({ ratio: 1 });
  }
  await shot(panel, 'specimen-materials');
  // Exercise the reduced-transparency root setting, independent of OS media-query support.
  const page = lane.page();
  const previous = await page.evaluate(() => {
    const root = document.documentElement;
    const value = root.getAttribute('data-transparency');
    root.setAttribute('data-transparency', 'reduce');
    return value;
  });
  try {
    for (const [kind, label, token] of samples) {
      const sample = lane.locator('.material-' + kind).filter({ hasText: label });
      expect(await sample.evaluate((node, surface) => {
        const probe = document.createElement('span');
        probe.hidden = true;
        probe.style.backgroundColor = 'var(' + surface + ')';
        node.append(probe);
        const colour = getComputedStyle(probe).backgroundColor;
        probe.remove();
        return getComputedStyle(node).backgroundColor === colour;
      }, token)).toBe(true);
    }
    await shot(panel, 'specimen-solid');
  } finally {
    await page.evaluate(value => {
      if (value === null) document.documentElement.removeAttribute('data-transparency');
      else document.documentElement.setAttribute('data-transparency', value);
    }, previous);
  }
}

async function dialogs(page: Page, lane: Locator) {
  const examples = [['sm', 'Delete nas?'], ['md', 'Add device'], ['lg', 'Session recording']] as const;
  let width = 0;
  for (const [size, name] of examples) {
    const opener = lane.getByRole('button', { name: 'Open ' + size, exact: true });
    await centre(opener);
    await opener.press('Enter');
    const dialog = page.getByRole('dialog', { name, exact: true });
    await expect(dialog).toHaveCSS('opacity', '1');
    await expect(dialog).toHaveAttribute('aria-modal', 'true');
    const current = await dialog.evaluate(node => node.getBoundingClientRect().width);
    expect(current).toBeGreaterThan(width);
    width = current;
    const cancel = dialog.getByRole('button', { name: 'Cancel' });
    await expect(cancel).toBeFocused();
    await page.keyboard.press('Shift+Tab');
    await expect(dialog.getByRole('button', { name: 'Close', exact: true })).toBeFocused();
    await page.keyboard.press('Shift+Tab');
    await expect(dialog.getByRole('button', { name: size === 'sm' ? 'Delete nas' : 'Save' })).toBeFocused();
    await page.keyboard.press('Tab');
    await expect(dialog.getByRole('button', { name: 'Close', exact: true })).toBeFocused();
    await page.keyboard.press('Tab');
    await expect(cancel).toBeFocused();
    if (size === 'lg') {
      const backing = dialog.locator(':scope > .glass-layer[data-solid]');
      await expect(backing).toHaveCSS('opacity', '1');
      await expect(backing).toHaveCSS('background-color', /^rgb\(\d+, \d+, \d+\)$/);
      const lines = dialog.getByRole('listitem');
      await expect(lines).toHaveCount(24);
      await lines.last().scrollIntoViewIfNeeded();
      await expect(lines.last()).toBeInViewport({ ratio: 1 });
    }
    await shot(cancel, 'specimen-dialog-' + size);
    await page.keyboard.press(size === 'md' ? 'Enter' : 'Escape');
    await expect(dialog).toBeHidden();
    await expect(opener).toBeFocused();
  }
}

if (process.env['VITE_ANIMA_SPECIMEN'] === '1') {
  for (const theme of ['light', 'dark'] as const) {
    test.describe('Containers specimen in ' + theme, () => {
      test.use({ viewport: { width: 1280, height: 960 }, colorScheme: theme });
      test('component gallery only: manual tabs, status, tables, retry, materials and dialogs', async ({ page, watch, hub }) => {
        await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
        await page.goto('/specimen');
        const lane = page.getByRole('region', { name: 'Containers', exact: true });
        await expect(lane).toBeVisible();
        await page.evaluate(() => document.fonts.ready);
        await moveTabs(lane);
        await checkBadges(lane);
        await checkTables(lane);
        await retry(lane);
        await checkMaterials(lane);
        await dialogs(page, lane);
        expect(hub.recording.foreignRequests).toBe(0);
        expect(watch.pageErrors).toEqual([]);
      });
    });
  }
} else {
  test('the ordinary client keeps the component specimen private', async ({ page }) => {
    await page.goto('/specimen');
    await expect(page.getByRole('heading', { name: 'Page not found', level: 1 })).toBeVisible();
    await expect(page.getByRole('region', { name: 'Containers', exact: true })).toHaveCount(0);
  });
}
