import type { Locator, Page } from '@playwright/test';
import { ENTRIES } from '../../../../src/lib/catalogue/fixtures/entries';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';

test.use({ signedIn: true, reducedMotion: 'reduce' });

async function catalogue(page: Page) {
  let reads = 0;
  const mutations: string[] = [];
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables?: { deviceId?: string } };
    if (query.includes('mutation Catalogue')) {
      mutations.push('unexpected catalogue mutation');
      return route.abort();
    }
    if (query.includes('query HostingMachines')) {
      const edges = [{ name: 'nas', id: DEVICE_IDS.nas }, { name: 'gpu-box', id: DEVICE_IDS.gpuBox }].map(machine => ({
        node: { ...machine, status: 'UP', metricsSource: 'DAEMON', readings: null, ssh: { enabled: true } },
      }));
      return route.fulfill({ json: { data: { devices: { edges, pageInfo: { hasNextPage: false, endCursor: null } } } } });
    }
    if (query.includes('query Containers') && variables?.deviceId === DEVICE_IDS.nas) {
      return route.fulfill({ json: { data: { containers: [] } } });
    }
    if (query.includes('query CatalogueHardware')) return route.fulfill({ json: { data: { capabilities: [] } } });
    if (!query.includes('query CatalogueEntries')) return route.fallback();
    reads++;
    if (reads === 1) return route.fulfill({ json: { errors: [{ message: 'Recipes temporarily unavailable.', extensions: { code: 'CONFLICT' } }] } });
    const catalogueEntries = ENTRIES.map(entry => entry.id === 'code-server'
      ? { ...entry, networkPorts: [{ port: 8443, protocols: ['tcp'] }], composeFile: 'services:\n  app:\n    image: example/ollama:0.9\n' }
      : entry);
    return route.fulfill({ json: { data: { catalogueEntries } } });
  });
  return { reads: () => reads, mutations };
}

async function capture(page: Page, target: Locator, name: string) {
  await target.evaluate(node => node.scrollIntoView({ block: 'center', inline: 'nearest' }));
  await expect(target).toBeInViewport({ ratio: 1 });
  const fits = await target.evaluate(node => {
    const rect = node.getBoundingClientRect();
    return node.scrollWidth <= node.clientWidth && [rect.top + 2, rect.bottom - 2].every(y =>
      node.contains(document.elementFromPoint(rect.left + rect.width / 2, y)));
  });
  expect(fits).toBe(true);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function recover(page: Page, panel: Locator, activate: (button: Locator) => Promise<void>, width: number) {
  await expect(panel.getByRole('alert')).toContainText('Recipes temporarily unavailable.');
  await page.evaluate(async enlarged => {
    if (enlarged) document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  }, width === 320);
  const retry = panel.getByRole('button', { name: 'Try again' });
  await capture(page, retry, 'error');
  await activate(retry);
  const entries = panel.getByRole('region', { name: 'Entries' });
  await expect(entries).toContainText('4 entries');
  await expect(entries.getByRole('heading', { name: /Programming/ })).toBeVisible();
  return entries;
}

for (const [width, theme] of [[1280, 'dark'], [1280, 'light'], [320, 'dark'], [390, 'light']] as const) {
  test.describe('H55 catalogue at ' + String(width) + 'px ' + theme, () => {
    const phone = width < 768;
    const activate = (button: Locator) => phone ? button.tap() : button.press('Enter');
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });
    test.beforeEach(async ({ page }) => {
      await page.addInitScript(settings => {
        localStorage.setItem('anima.theme', settings.theme);
        if (settings.width === 320) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
      }, { width, theme });
    });

    test('retry and choose another machine without queuing an install', async ({ page, watch }) => {
      const requests = await catalogue(page);
      await page.goto('/hosting');
      const opener = page.getByRole('button', { name: 'Install from the catalogue', exact: true });
      await activate(opener);
      const dialog = page.getByRole('dialog');
      await expect(dialog).toHaveAccessibleName('Install on nas');
      await expect(dialog).toHaveCSS('opacity', '1');
      const entries = await recover(page, dialog, activate, width);
      const machine = dialog.getByRole('combobox', { name: 'Machine' });
      await expect(machine).toHaveValue(DEVICE_IDS.nas);
      await machine.selectOption(DEVICE_IDS.gpuBox);
      await expect(dialog).toHaveAccessibleName('Install on gpu-box');
      await capture(page, machine, 'machine');
      await entries.getByRole('combobox', { name: 'Class' }).selectOption('SHELL');
      await expect(entries).toContainText('1 entry');
      const row = entries.getByRole('button', { name: /code-server/ });
      await capture(page, row, 'picker');
      if (!phone) {
        await entries.getByRole('searchbox').press('ArrowDown');
        await expect(row).toBeFocused();
        await expect(row).toHaveAttribute('aria-pressed', 'true');
      }
      await activate(row);
      const details = dialog.getByRole('region', { name: 'About code-server' });
      await expect(details).toBeVisible();
      await expect(details).toContainText('Fit on your machines');
      await expect(dialog.getByRole('group', { name: 'code-server recipe' })).toBeFocused();
      const install = details.getByRole('button', { name: 'Install on gpu-box' });
      await expect(install).toHaveAttribute('aria-disabled', 'true');
      await expect(install).toHaveAccessibleDescription(/confirms the digest/);
      await capture(page, install, 'refused');
      await activate(details.getByRole('button', { name: 'Close the description' }));
      await expect(row).toBeFocused();
      if (phone) await dialog.getByRole('button', { name: 'Close', exact: true }).tap();
      else await page.keyboard.press('Escape');
      await expect(opener).toBeFocused();
      expect(requests.reads()).toBe(2);
      expect(requests.mutations).toEqual([]);
      expect(watch.pageErrors).toEqual([]);
    });

    recipeTest(activate, width);
  });
}

function recipeTest(activate: (button: Locator) => Promise<void>, width: number) {
  const phone = width < 768;
  test('clear conflicting filters, inspect a shell recipe and return to its row', async ({ page, watch }) => {
    const requests = await catalogue(page);
    await page.goto('/hosting/catalogue');
    const region = page.getByRole('region', { name: 'Catalogue', exact: true });
    const entries = await recover(page, region, activate, width);
    const choice = entries.getByRole('combobox', { name: 'Class' });
    const tag = entries.getByRole('combobox', { name: 'Tag' });
    await choice.selectOption('SHELL');
    await tag.selectOption('database');
    await expect(entries).toContainText('No entry matches');
    const clear = entries.getByRole('button', { name: 'Clear filters' });
    await capture(page, clear, 'empty');
    await activate(clear);
    await expect(choice).toHaveValue('ALL');
    await expect(tag).toHaveValue('');
    await expect(entries).toContainText('4 entries');
    await tag.selectOption('programming');
    const shell = entries.getByRole('button', { name: /code-server/ });
    await expect(shell).toContainText('Not reviewed');
    await expect(shell).toContainText('Shell');
    await expect(shell).toContainText('8443');
    await expect(shell).toContainText('gpu-box');
    await capture(page, shell, 'recipe');
    await activate(shell);
    const about = page.getByRole('region', { name: 'About code-server' });
    await expect(about).toBeVisible();
    await expect(about.getByRole('region', { name: 'Recipe requirements' })).toContainText('Named volumes');
    const close = phone ? page.getByRole('dialog').getByRole('button', { name: 'Close', exact: true }) :
      page.getByRole('button', { name: 'Close inspector' });
    await activate(close);
    await expect(shell).toBeFocused();
    expect(requests.reads()).toBe(2);
    expect(requests.mutations).toEqual([]);
    expect(watch.pageErrors).toEqual([]);
  });
}
