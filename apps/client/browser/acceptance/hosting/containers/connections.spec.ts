import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { DEVICE_IDS } from '../../screens';
import { checkMemberships, retryWithMemberships } from './network-memberships';
import { delayFirstRetry, failFirstRead } from './network-reads';

test.use({
  reducedMotion: 'reduce',
  hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, {
      fixtures: loaded => ({
        ...loaded,
        devices: loaded.devices.map(row => row.id === DEVICE_IDS.nas
          ? { ...row, ssh: { enabled: true, credentialStored: true, hostKey: { __typename: 'HostKey' } } }
          : row),
      }),
    });
    await hub.signIn();
    await use(hub);
  },
});

async function checkLayout(dialog: Locator, close: Locator, retry: Locator, phone: boolean) {
  await expect(close).toBeInViewport({ ratio: 1 });
  if (phone) {
    for (const button of [retry, close]) {
      expect(await button.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
    }
  }
  const heading = dialog.getByRole('heading', { name: 'Ports and networks' });
  expect(await heading.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
  expect(await dialog.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
}

async function inventory(page: Page, width: number) {
  const phone = width < 768;
  const activate = (button: Locator) => phone ? button.tap() : button.press('Enter');
  await page.addInitScript(size => {
    localStorage.setItem('anima.theme', size === 390 ? 'light' : 'dark');
    if (size === 320) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
  }, width);
  await page.goto('/hosting/machines/' + DEVICE_IDS.nas);
  await activate(page.getByRole('radio', { name: 'Containers', exact: true }));
  const table = page.getByRole('table', { name: 'The applications and the containers of each machine' });
  await expect(table.getByRole('row', { name: /tracks-app-1/ })).toBeVisible();
  await page.evaluate(async enlarged => {
    if (enlarged) document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  }, width === 320);
  return activate;
}

for (const width of [1280, 320, 390]) {
  test.describe('H83 network observations at ' + String(width) + 'px', () => {
    const phone = width < 768;
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });

    recovery(width, phone);
    dismissPending(width, phone);
    emptyAfterRetry(width);
    reopenDuringRetry(width);

    if (width === 320) {
      test('retry labels only the internal membership and excludes a similarly named container', async ({ page, hub, watch }) => {
        const reads = await retryWithMemberships(page);
        const activate = await inventory(page, width);
        const opener = page.getByRole('button', { name: 'Ports and networks for tracks-app-1', exact: true });
        await activate(opener);
        const dialog = page.getByRole('dialog', { name: 'Ports and networks' });
        await checkMemberships(dialog);
        await dialog.getByRole('button', { name: 'Close', exact: true }).tap();
        await expect(opener).toBeFocused();
        expect(reads()).toBe(2);
        expect(hub.recording.where({ operation: 'ContainerDetail' })).toHaveLength(0);
        expect(watch.pageErrors).toEqual([]);
      });
    }

    test('switching containers clears previous ports, image status and network memberships', async ({ page, watch }) => {
      const activate = await inventory(page, width);
      await activate(page.getByRole('button', { name: 'Look for newer images' }));
      await expect(page.getByRole('row', { name: /tracks-app-1/ })).toContainText('Newer image');
      const dialog = page.getByRole('dialog', { name: 'Ports and networks' });
      for (const [name, image, ports, membership] of [
        ['tracks-worker-1', 'Up to date', 'Docker reported no ports.', 'tracks_default'],
        ['recorder', 'Availability unknown', '0.0.0.0:8083->8083/tcp', 'Docker reported this name on no network.'],
      ] as const) {
        const opener = page.getByRole('button', { name: 'Ports and networks for ' + name, exact: true });
        await activate(opener);
        await expect(dialog).toHaveCSS('opacity', '1');
        await expect(dialog).toContainText(name + ' on nas');
        await expect(dialog.getByRole('region', { name: 'Image' })).toContainText(image);
        const reported = dialog.getByRole('region', { name: 'Reported ports' });
        await expect(reported).toContainText(ports);
        const networks = dialog.getByRole('region', { name: 'Networks' });
        await expect(networks).toContainText(membership);
        if (name === 'recorder') {
          await expect(networks).not.toContainText('tracks_default');
          await expect(dialog).toContainText('Built here, or the tag moved');
        }
        await networks.getByRole('listitem').evaluate(node => node.scrollIntoView({ block: 'center' }));
        await expect(networks.getByRole('listitem')).toBeInViewport({ ratio: 1 });
        await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
        await activate(dialog.getByRole('button', { name: 'Close', exact: true }));
        await expect(opener).toBeFocused();
      }
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

function recovery(width: number, phone: boolean) {
  test('recover the selected container networks without reading operator detail', async ({ page, hub, watch }) => {
    const { resume, reads } = await failFirstRead(page);
    const activate = await inventory(page, width);
    const opener = page.getByRole('button', { name: 'Ports and networks for tracks-app-1', exact: true });
    await activate(opener);
    const dialog = page.getByRole('dialog', { name: 'Ports and networks' });
    const networks = dialog.getByRole('region', { name: 'Networks' });
    try {
      await expect(networks.getByRole('status')).toContainText('Reading networks on nas');
      await expect(dialog).toContainText('0.0.0.0:3000->3000/tcp');
      await expect(dialog).toContainText('Availability not checked');
    } finally {
      resume();
    }
    await expect(dialog).toHaveCSS('opacity', '1');
    await expect(networks.getByRole('alert')).toContainText('Network inventory unavailable.');
    const retry = networks.getByRole('button', { name: 'Read again' });
    await retry.scrollIntoViewIfNeeded();
    await expect(retry).toBeInViewport({ ratio: 1 });
    const close = dialog.getByRole('button', { name: 'Close', exact: true });
    await checkLayout(dialog, close, retry, phone);
    await page.screenshot({ path: test.info().outputPath('network-error.png'), scale: 'css', animations: 'disabled' });
    await activate(retry);
    await expect(networks.getByText('tracks_default')).toBeVisible();
    await expect(networks).toContainText('bridge · local');
    await expect(networks.getByRole('listitem')).toHaveCount(1);
    await expect(networks.getByRole('alert')).toHaveCount(0);
    await networks.getByRole('listitem').evaluate(node => node.scrollIntoView({ block: 'center' }));
    await expect(networks.getByRole('listitem')).toBeInViewport({ ratio: 1 });
    expect(await networks.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
    await page.screenshot({ path: test.info().outputPath('network-ready.png'), scale: 'css', animations: 'disabled' });
    if (phone) await close.tap();
    else await page.keyboard.press('Escape');
    await expect(dialog).toBeHidden();
    await expect(opener).toBeFocused();
    expect(reads()).toBe(2);
    expect(hub.recording.where({ operation: 'ContainerDetail' })).toHaveLength(0);
    expect(watch.pageErrors).toEqual([]);
  });
}

function dismissPending(width: number, phone: boolean) {
  test('a late network error cannot replace a different open container or steal its focus', async ({ page, hub, watch }) => {
    const { resume, reads } = await failFirstRead(page);
    const activate = await inventory(page, width);
    const opener = (name: string) => page.getByRole('button', { name: 'Ports and networks for ' + name, exact: true });
    const dialog = page.getByRole('dialog', { name: 'Ports and networks' });
    const networks = dialog.getByRole('region', { name: 'Networks' });
    const close = dialog.getByRole('button', { name: 'Close', exact: true });
    const focused = await page.evaluate(() => matchMedia('(pointer: coarse)').matches) ? dialog : close;
    const open = async (name: string) => {
      if (phone) return opener(name).tap();
      await page.getByRole('button', { name: 'Log of ' + name, exact: true }).focus();
      await page.keyboard.press('Tab');
      await expect(opener(name)).toBeFocused();
      await page.keyboard.press('Enter');
      await expect(close).toHaveCSS('outline-style', 'solid');
    };
    let failed;
    try {
      await open('recorder');
      await expect(networks.getByRole('status')).toContainText('Reading networks on nas');
      await expect.poll(reads).toBe(1);
      await networks.scrollIntoViewIfNeeded();
      await expect(networks.getByRole('status')).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: test.info().outputPath('pending.png'), animations: 'disabled', scale: 'css' });
      if (phone) await close.tap();
      else await page.keyboard.press('Escape');
      await expect(dialog).toBeHidden();
      await expect(opener('recorder')).toBeFocused();
      await open('tracks-app-1');
      await expect(networks.getByText('tracks_default')).toBeVisible();
      await expect(focused).toBeFocused();
      failed = page.waitForResponse(response => response.request().postData()?.includes('query ContainerNetworks') === true);
    } finally {
      resume();
    }
    const late = await failed;
    expect(await late.text()).toContain('Network inventory unavailable.');
    await page.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
    await expect(focused).toBeFocused();
    await expect(dialog).toContainText('tracks-app-1 on nas');
    await expect(dialog).toContainText('0.0.0.0:3000->3000/tcp');
    await expect(dialog.getByRole('alert')).toHaveCount(0);
    await expect(networks.getByRole('listitem')).toHaveCount(1);
    await networks.getByText('tracks_default').scrollIntoViewIfNeeded();
    await expect(networks.getByText('tracks_default')).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: test.info().outputPath('still-selected.png'), animations: 'disabled', scale: 'css' });
    await activate(close);
    await expect(opener('tracks-app-1')).toBeFocused();
    expect(reads()).toBe(2);
    expect(hub.recording.where({ operation: 'ContainerDetail' })).toHaveLength(0);
    expect(watch.pageErrors).toEqual([]);
  });
}

function emptyAfterRetry(width: number) {
  test('keyboard retry survives another failure and an empty network report', async ({ page, hub, watch }, info) => {
    let reads = 0;
    let resume!: () => void;
    const held = new Promise<void>(resolve => { resume = resolve; });
    await page.route(HUB_ORIGIN + '/graphql', async route => {
      const wire = route.request().postDataJSON() as { query: string; variables: unknown };
      if (!wire.query.includes('query ContainerNetworks')) return route.fallback();
      expect(wire.variables).toEqual({ deviceId: DEVICE_IDS.nas });
      if (++reads === 3) {
        await held;
        return route.fulfill({ json: { data: { containerNetworks: [] } } });
      }
      const message = reads === 1 ? 'Network lookup unavailable.' : 'Still unable to read networks.';
      return route.fulfill({ json: { errors: [{ message, extensions: { code: 'CONFLICT' } }] } });
    });
    const activate = await inventory(page, width);
    const opener = page.getByRole('button', { name: 'Ports and networks for tracks-app-1', exact: true });
    await activate(opener);
    const dialog = page.getByRole('dialog', { name: 'Ports and networks' });
    await expect(dialog).toHaveCSS('opacity', '1');
    const close = dialog.getByRole('button', { name: 'Close', exact: true });
    const networks = dialog.getByRole('region', { name: 'Networks' });
    const retry = networks.getByRole('button', { name: 'Read again' });
    await expect(networks.getByRole('alert')).toHaveText('Network lookup unavailable.');
    await retry.press('Enter');
    await expect(networks.getByRole('alert')).toHaveText('Still unable to read networks.');
    await page.screenshot({ path: info.outputPath('repeated.png'), scale: 'css' });
    await expect(retry).toBeFocused({ timeout: 1500 });
    await expect(retry).toBeInViewport({ ratio: 1 });
    try {
      await page.keyboard.press('Space');
      await expect(networks.getByRole('status')).toContainText('Reading networks on nas');
      await expect(retry).toBeFocused();
      await expect(retry).toBeDisabled();
      await page.keyboard.press('Enter');
      if (width === 390) await page.keyboard.press('Tab');
    } finally {
      resume();
    }
    await expect(networks.getByRole('listitem')).toHaveText('Docker reported this name on no network.');
    await expect(retry).toHaveCount(0);
    await expect(networks.getByRole('alert')).toHaveCount(0);
    await expect(dialog).toContainText('0.0.0.0:3000->3000/tcp');
    await expect(width === 390 ? close : networks.getByRole('heading')).toBeFocused();
    await expect(networks.getByRole('listitem')).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath('empty.png'), scale: 'css' });
    await page.keyboard.press('Escape');
    await expect(opener).toBeFocused();
    expect(reads).toBe(3);
    expect(hub.recording.where({ operation: 'ContainerDetail' })).toHaveLength(0);
    expect(watch.pageErrors).toEqual([]);
  });
}

function reopenDuringRetry(width: number) {
  test('a late successful retry cannot clear a newer error after reopening the same container', async ({ page, hub, watch }, info) => {
    const { release, reads } = await delayFirstRetry(page);
    const activate = await inventory(page, width);
    const opener = page.getByRole('button', { name: 'Ports and networks for tracks-app-1', exact: true });
    const dialog = page.getByRole('dialog', { name: 'Ports and networks' });
    const networks = dialog.getByRole('region', { name: 'Networks' });
    const retry = networks.getByRole('button', { name: 'Read again' });
    const alert = networks.getByRole('alert');
    let response;
    try {
      await activate(opener);
      await expect(alert).toHaveText('First read failed.');
      await retry.press('Enter');
      await expect.poll(reads).toBe(2);
      await expect(retry).toBeDisabled();
      await activate(dialog.getByRole('button', { name: 'Close', exact: true }));
      await expect(opener).toBeFocused();
      await activate(opener);
      await expect(alert).toHaveText('Newer read failed.');
      await retry.focus();
      response = page.waitForResponse(reply => reply.request().postData()?.includes('query ContainerNetworks') === true);
    } finally {
      release();
    }
    const stale = await response;
    expect(await stale.text()).toContain('tracks_default');
    await page.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
    await expect(alert).toHaveText('Newer read failed.');
    await expect(networks.getByRole('listitem')).toHaveCount(0);
    await expect(retry).toBeFocused();
    await expect(retry).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath('reopened.png'), scale: 'css', animations: 'disabled' });
    await page.keyboard.press('Space');
    await expect(networks.getByText('tracks_default')).toBeVisible();
    await expect(networks.getByRole('heading')).toBeFocused();
    await expect(alert).toHaveCount(0);
    await page.keyboard.press('Escape');
    await expect(opener).toBeFocused();
    expect(reads()).toBe(4);
    expect(hub.recording.where({ operation: 'ContainerDetail' })).toHaveLength(0);
    expect(watch.pageErrors).toEqual([]);
  });
}
