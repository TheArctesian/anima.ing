import type { Locator, Page } from '@playwright/test';
import { DEVICE_IDS, onOperations } from '../../gallery/steps';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { expect, test } from '../../test-hub';

const id = DEVICE_IDS.gpuBox;
const drives = [{
  name: 'nvme0n1', kind: 'NVME', sizeBytes: 10000, mounted: true,
  mounts: [{ path: '/', percent: 80, sizeBytes: 10000, usedBytes: 8000 }],
}];

test.use({
  reducedMotion: 'reduce',
  hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, {
      fixtures: loaded => ({
        ...loaded,
        devices: loaded.devices.map(device => device.id === id ? { ...device, storage: { drives } } : device),
      }),
    });
    await hub.signIn();
    await use(hub);
  },
});

async function capture(target: Locator, name: string) {
  await target.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(target).toBeInViewport({ ratio: 1 });
  const page = target.page();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function folderPages(page: Page) {
  const reads: unknown[] = [];
  const writes: unknown[] = [];
  const cache = { id: 'cache', path: '/cache' };
  const source = { id: 'src', path: '/source' };
  let saved: string[] | null = null;
  await onOperations(page, ['DeviceStorageReport'], route => {
    const storage = { folderIds: saved, savedFolderIds: saved, folderPaths: saved ? [source.path] : [], report: null };
    return route.fulfill({ json: { data: { device: { storage } } } });
  });
  await onOperations(page, ['BrowseStorageFolders'], route => {
    const { variables } = route.request().postDataJSON() as { variables: unknown };
    reads.push(variables);
    // The second page is stale. Reject it, then deduplicate the overlapping page on retry.
    const storageDirectory = reads.length === 1 ? { path: '/', more: true, children: [cache] }
      : reads.length === 2 ? { path: '/other', more: false, children: [{ id: 'wrong', path: '/other/docs' }] }
      : { path: '/', more: false, children: [cache, source] };
    return route.fulfill({ json: { data: { device: { storageDirectory } } } });
  });
  await onOperations(page, ['SaveStorageFolders'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { folderIds: string[] } };
    writes.push(variables);
    if (writes.length > 1) saved = variables.folderIds;
    return route.fulfill({ json: { data: { setStorageFolders: saved !== null } } });
  });
  return { reads, writes };
}

async function dockerReads(page: Page) {
  await onOperations(page, ['DeviceStorageReport'], route => {
    const storage = { folderIds: null, savedFolderIds: null, folderPaths: [], report: null };
    return route.fulfill({ json: { data: { device: { storage } } } });
  });
  const requests: unknown[] = [];
  let release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  await onOperations(page, ['ContainerStorage'], async route => {
    const { variables } = route.request().postDataJSON() as { variables: unknown };
    requests.push(variables);
    if (requests.length === 1) {
      return route.fulfill({ json: { errors: [{ message: 'Storage unavailable.', extensions: { code: 'CONFLICT' } }] } });
    }
    await held;
    const containerStorage = {
      images: [],
      usage: [{ type: 'Local Volumes', totalCount: 2, activeCount: 1, size: '4 GB', reclaimable: '1 GB' }],
      volumes: [
        { name: 'data', driver: 'local', size: '3 GB', containerCount: 1, containers: ['postgres'] },
        { name: 'spare', driver: 'local', size: '1 GB', containerCount: 0, containers: [] },
      ],
    };
    return route.fulfill({ json: { data: { containerStorage } } });
  });
  return { requests, release };
}

async function inspectVolumes(page: Page, activate: (control: Locator) => Promise<void>) {
  const report = page.locator('details').filter({ has: page.getByText('Docker disk usage', { exact: true }) });
  await expect(report.getByText('Docker disk usage', { exact: true })).toBeVisible();
  await expect(report.getByText('Local Volumes', { exact: true })).toBeVisible();
  await expect(report).toContainText(/4\s*GB/);
  const data = page.locator('summary').filter({ hasText: 'data · 3 GB' });
  const spare = page.locator('summary').filter({ hasText: 'spare · 1 GB' });
  await activate(data);
  await activate(spare);
  const dataVolume = page.locator('details').filter({ has: data });
  const spareVolume = page.locator('details').filter({ has: spare });
  await expect(dataVolume).toHaveJSProperty('open', true);
  await expect(spareVolume).toHaveJSProperty('open', true);
  await expect(dataVolume).toHaveText(/^\s*data · 3 GB\s*local · postgres\s*$/);
  await expect(spareVolume).toHaveText(/^\s*spare · 1 GB\s*local · No consumers reported\s*$/);
  await capture(spare, 'docker-volumes');
  await activate(page.getByRole('button', { name: 'Close Docker' }));
  await expect(page.getByRole('button', { name: 'Refresh Docker' })).toHaveCount(0);
  await expect(data).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Explore Docker' })).toHaveAttribute('aria-expanded', 'false');
}

async function recoverPage(panel: Locator, activate: (control: Locator) => Promise<void>) {
  const folders = panel.getByRole('region', { name: 'Device folders' });
  const more = folders.getByRole('button', { name: 'Load more folders' });
  await activate(more);
  const alert = folders.getByRole('alert');
  await expect(alert).toContainText('Couldn’t read this folder');
  const first = folders.getByRole('button', { name: 'Open /cache', exact: true });
  await expect(first).toBeVisible();
  await expect(folders.getByRole('button', { name: /other/ })).toHaveCount(0);
  await capture(alert, 'stale-page');
  await activate(folders.getByRole('button', { name: 'Retry' }));
  const add = folders.getByRole('button', { name: 'Add /source' });
  await activate(add);
  await expect(add).toBeDisabled();
  await expect(first).toHaveCount(1);
  await expect(more).toHaveCount(0);
  await expect(alert).toHaveCount(0);
  return folders;
}

for (const width of [430, 1280]) {
  const phone = width === 430;
  const activate = (control: Locator) => phone ? control.tap() : control.press('Enter');
  for (const theme of ['light', 'dark']) {
    test.describe('Device storage at ' + String(width) + 'px in ' + theme, () => {
      test.use({ viewport: { width, height: 850 }, hasTouch: phone });
      test.beforeEach(async ({ page }) => {
        await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      });

      test('MET-037: retry a stale folder page and a refused selection without losing the draft', async ({ page, watch }) => {
        const { reads, writes } = await folderPages(page);
        await page.goto('/devices/' + id + '?tab=storage');
        const panel = page.getByRole('region', { name: 'Storage folders' });
        await activate(panel.getByRole('button', { name: 'Edit folders' }));
        await activate(panel.getByRole('button', { name: 'Browse folders' }));
        const folders = await recoverPage(panel, activate);
        expect(reads).toEqual([0, 1, 1].map(offset => ({ id, parent: null, offset })));
        const save = panel.getByRole('button', { name: 'Save selection' });
        await activate(save);
        const status = panel.getByRole('status');
        await expect(status).toContainText('Could not save the folder selection');
        await expect(panel.getByRole('checkbox', { name: '/source' })).toBeChecked();
        await capture(status, 'refused-selection');
        await activate(save);
        await expect(status).toContainText('Saved to the hub');
        await expect(panel).toContainText('1 selected');
        await expect(folders).toHaveCount(0);
        const change = { deviceId: id, folderIds: ['src'] };
        expect(writes).toEqual([change, change]);
        expect(watch.pageErrors).toEqual([]);
      });

      test('HOST-020 MET-029: refresh failed device Docker usage and inspect both volume consumer states', async ({ page, watch }) => {
        const { requests, release } = await dockerReads(page);
        await page.goto('/devices/' + id + '?tab=storage');
        const explore = page.getByRole('button', { name: 'Explore Docker' });
        await expect(explore).toBeVisible();
        expect(requests).toEqual([]);
        await activate(explore);
        const alert = page.getByRole('alert').filter({ hasText: 'Storage unavailable.' });
        await capture(alert, 'docker-error');
        const refresh = page.getByRole('button', { name: 'Refresh Docker' });
        await activate(refresh);
        try {
          await expect(page.getByRole('status').filter({ hasText: 'Reading Docker storage' })).toBeVisible();
          await expect(alert).toHaveCount(0);
        } finally {
          release();
        }
        await inspectVolumes(page, activate);
        expect(requests).toEqual([{ deviceId: id }, { deviceId: id }]);
        expect(watch.pageErrors).toEqual([]);
      });
    });
  }
}
