import type { Page } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { DEVICE_IDS } from '../screens';
import { standInShell } from '../../design/shell';
import { BEARER_TOKEN, HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

test.use({
  hasTouch: true,
  reducedMotion: 'reduce',
  hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, {
      fixtures: loaded => ({
        ...loaded,
        devices: loaded.devices.map(row => row.id === DEVICE_IDS.gpuBox
          ? { ...row, ssh: { enabled: true, credentialStored: true, hostKey: { __typename: 'HostKey' } } }
          : row),
      }),
    });
    await hub.signIn();
    await use(hub);
  },
});

for (const width of [320, 1280]) {
  test('H106: reject a cleanup receipt for different classes at ' + String(width) + 'px', async ({ page, watch }) => {
    const phone = width === 320;
    await page.setViewportSize({ width, height: 740 });
    await page.addInitScript(narrow => {
      localStorage.setItem('anima.theme', narrow ? 'dark' : 'light');
      if (narrow) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
    }, phone);
    const submissions: unknown[] = [];
    await page.route(HUB_ORIGIN + '/graphql', async route => {
      const request = route.request().postDataJSON() as { query: string; variables: { input?: unknown } };
      if (request.query.includes('query ContainerStorage')) {
        return route.fulfill({ json: { errors: [{ message: 'Storage unavailable', extensions: { code: 'CONFLICT' } }] } });
      }
      if (!request.query.includes('mutation HostingQueuePrune')) return route.fallback();
      submissions.push(request.variables.input);
      return route.fulfill({ json: { data: { queueDockerPrune: {
        id: '0190a000-0000-7000-8000-000000000106', deviceId: DEVICE_IDS.gpuBox,
        state: 'queued', reason: null, what: ['NETWORKS'], removed: null,
      } } } });
    });
    await page.goto('/hosting/machines');
    const open = page.getByRole('button', { name: 'Clean up gpu-box' });
    if (phone) await open.tap();
    else await open.press('Enter');
    const dialog = page.getByRole('dialog', { name: 'Clean up gpu-box' });
    await expect(dialog).toContainText('Docker usage estimates are unavailable.');
    const networks = dialog.getByRole('checkbox', { name: 'Unused networks' });
    if (phone) await networks.tap();
    else await networks.press('Space');
    await expect(networks).not.toBeChecked();
    const submit = dialog.getByRole('button', { name: 'Clean up', exact: true });
    if (phone) await submit.tap();
    else await submit.press('Enter');
    const alert = dialog.getByRole('alert');
    await expect(alert).toContainText('The Hub did not return a receipt for the selected machine and classes.');
    await expect(submit).toHaveCount(0);
    await expect(networks).toBeDisabled();
    await page.evaluate(() => document.fonts.ready);
    await expect(dialog.locator('[data-more-below]')).toHaveCount(0);
    await page.screenshot({ path: test.info().outputPath('mismatch.png'), animations: 'disabled', scale: 'css' });
    await expect(alert).toBeInViewport({ ratio: 1 });
    await expect(alert).toBeFocused();
    if (phone) await dialog.getByRole('button', { name: 'Close', exact: true }).last().tap();
    else await page.keyboard.press('Escape');
    await expect(dialog).toHaveCount(0);
    if (!phone) await expect(open).toBeFocused();
    expect(submissions).toEqual([{ deviceId: DEVICE_IDS.gpuBox, what: ['CONTAINERS', 'IMAGES'] }]);
    expect(watch.pageErrors).toEqual([]);
  });
}

const receipt = {
  id: '0190a000-0000-7000-8000-000000000107', deviceId: DEVICE_IDS.gpuBox,
  state: 'queued', reason: null, what: ['CONTAINERS', 'IMAGES'], removed: null,
};

async function mismatchedPoll(page: Page) {
  const submissions: unknown[] = [];
  const reads: string[] = [];
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const request = route.request().postDataJSON() as { query: string; variables: { input?: unknown; id: string } };
    if (request.query.includes('mutation HostingQueuePrune')) {
      submissions.push(request.variables.input);
      return route.fulfill({ json: { data: { queueDockerPrune: receipt } } });
    }
    if (!request.query.includes('query HostingPruneStatus')) return route.fallback();
    reads.push(request.variables.id);
    const dockerPrune = reads.length === 1
      ? { ...receipt, what: ['NETWORKS'], state: 'done', removed: { containers: null, images: null, networks: { count: 7 } } }
      : { ...receipt, state: 'failed', reason: 'busy' };
    return route.fulfill({ json: { data: { dockerPrune } } });
  });
  return { submissions, reads };
}

for (const [width, height, theme] of [[1280, 800, 'dark'], [1024, 540, 'light']] as const) {
  test.describe('H106 desktop receipt at ' + String(width), () => {
    test.use({ viewport: { width, height }, hasTouch: false });

    test('reject a changed cleanup scope during polling and retry only the original receipt', async ({ page, watch }) => {
      const { submissions, reads } = await mismatchedPoll(page);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/hosting/machines');
      const open = page.getByRole('button', { name: 'Clean up gpu-box' });
      await open.press('Enter');
      const dialog = page.getByRole('dialog', { name: 'Clean up gpu-box' });
      await expect(dialog).toHaveCSS('opacity', '1');
      await dialog.getByRole('checkbox', { name: 'Unused networks' }).press('Space');
      await dialog.getByRole('button', { name: 'Clean up', exact: true }).press('Enter');
      const status = dialog.getByRole('status');
      await expect(status).toContainText('Queued for the machine.');
      await expect(dialog.getByText(receipt.id)).toBeVisible();
      await expect(dialog.getByRole('alert')).toHaveText('The Hub did not return the selected cleanup receipt.');
      await expect(status).toHaveText('Last observed · Queued for the machine.');
      await expect(dialog.getByText('7 networks removed')).toHaveCount(0);
      await expect(dialog.getByRole('button', { name: 'Clean up', exact: true })).toHaveCount(0);
      const retry = dialog.getByRole('button', { name: 'Retry status' });
      await page.evaluate(() => document.fonts.ready);
      await expect(dialog.getByRole('alert')).toBeInViewport({ ratio: 1 });
      await expect(retry).toBeInViewport({ ratio: 1 });
      await expect(dialog.locator('[data-more-below]')).toHaveCount(0);
      await page.screenshot({ path: test.info().outputPath('mismatched-poll.png'), animations: 'disabled', scale: 'css' });
      await retry.press('Enter');
      await expect(status).toHaveText('The machine is busy with a container change. Try again when it is ready.');
      await expect(dialog.getByRole('alert')).toHaveCount(0);
      await expect(retry).toHaveCount(0);
      await expect(dialog.getByText(receipt.id)).toBeVisible();
      await expect(status).toBeFocused();
      await expect(status).toBeInViewport({ ratio: 1 });
      await expect(status).not.toHaveCSS('outline-style', 'none');
      await page.screenshot({ path: test.info().outputPath('busy.png'), animations: 'disabled', scale: 'css' });
      await page.keyboard.press('Escape');
      await expect(open).toBeFocused();
      expect(reads).toEqual([receipt.id, receipt.id]);
      expect(submissions).toEqual([{ deviceId: receipt.deviceId, what: receipt.what }]);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

async function holdCleanup(page: Page, outcome: string) {
  let release!: () => void;
  const waiting = new Promise<void>(resolve => { release = resolve; });
  const submissions: unknown[] = [];
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const request = route.request().postDataJSON() as { query: string; variables: { input: unknown } };
    if (!request.query.includes('mutation HostingQueuePrune')) return route.fallback();
    submissions.push(request.variables.input);
    await waiting;
    if (outcome === 'timeout') return route.abort();
    if (outcome === 'refusal') {
      return route.fulfill({ json: { errors: [{ message: 'Cleanup refused.', extensions: { code: 'CONFLICT' } }] } });
    }
    return route.fulfill({ json: { data: { queueDockerPrune: { ...receipt, state: 'done' } } } });
  });
  return { release, submissions };
}

for (const outcome of ['receipt', 'refusal', 'timeout']) {
  test('H106: keep the cleanup request open until ' + outcome, async ({ page, watch }) => {
    const phone = outcome === 'receipt';
    await page.setViewportSize({ width: phone ? 320 : 1280, height: 740 });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), phone ? 'dark' : 'light');
    const { release, submissions } = await holdCleanup(page, outcome);
    await page.goto('/hosting/machines');
    const open = page.getByRole('button', { name: 'Clean up gpu-box' });
    if (phone) await open.tap();
    else await open.press('Enter');
    const dialog = page.getByRole('dialog', { name: 'Clean up gpu-box' });
    const networks = dialog.getByRole('checkbox', { name: /Unused networks/ });
    const submit = dialog.getByRole('button', { name: 'Clean up', exact: true });
    const cancel = dialog.getByRole('button', { name: 'Cancel', exact: true });
    await networks.uncheck();
    try {
      if (phone) await submit.tap();
      else await submit.press('Enter');
      await expect.poll(() => submissions.length).toBe(1);
      await expect(submit).toHaveAttribute('aria-busy', 'true');
      await page.keyboard.press('Escape');
      await expect(dialog).toHaveCount(1, { timeout: 1500 });
      await expect(cancel).toBeDisabled();
      await expect(networks).toBeDisabled();
      await expect(networks).not.toBeChecked();
      if (!phone) {
        await page.mouse.click(4, 4);
        await submit.press('Enter');
      }
      await expect(dialog.getByRole('status').filter({ hasText: 'Waiting for the Hub' })).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: test.info().outputPath('waiting.png'), scale: 'css', animations: 'disabled' });
      if (outcome === 'timeout') await expect(dialog.getByRole('alert')).toBeVisible({ timeout: 15_000 });
    } finally {
      release();
    }
    if (phone) {
      await expect(dialog.getByText(receipt.id)).toBeVisible();
      await expect(dialog.getByRole('status')).toBeFocused();
    } else {
      const alert = dialog.getByRole('alert');
      await expect(alert).toHaveText(outcome === 'refusal' ? 'Cleanup refused.' : /may have been queued/);
      await expect(alert).toBeFocused();
      expect(await alert.evaluate(node => {
        const { left, right, top, bottom } = node.getBoundingClientRect();
        return [left + 2, right - 2].every(x => [top + 2, bottom - 2].every(y => node.contains(document.elementFromPoint(x, y))));
      })).toBe(true);
      if (outcome === 'timeout') await expect(submit).toHaveCount(0);
      else {
        await expect(cancel).toBeEnabled();
        await expect(submit).toBeEnabled();
        await expect(networks).not.toBeChecked();
      }
    }
    await page.screenshot({ path: test.info().outputPath(outcome + '.png'), scale: 'css', animations: 'disabled' });
    await page.keyboard.press('Escape');
    await expect(dialog).toHaveCount(0);
    if (!phone) await expect(open).toBeFocused();
    expect(submissions).toEqual([{ deviceId: receipt.deviceId, what: receipt.what }]);
    expect(watch.pageErrors).toEqual([]);
  });
}

async function holdTokenRead(page: Page) {
  await page.evaluate(() => {
    const bridge = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (command: string, args: unknown) => Promise<unknown> };
    const invoke = bridge.invoke;
    const stalled = new Promise<void>(resolve => window.addEventListener('release-token', () => resolve(), { once: true }));
    bridge.invoke = async (command, args) => {
      if (command === 'access_token_read') {
        bridge.invoke = invoke;
        await stalled;
      }
      return invoke(command, args);
    };
  });
  return () => page.evaluate(() => window.dispatchEvent(new Event('release-token')));
}

for (const width of [320, 390, 1280]) {
  test('H106: leave a stalled cleanup before the Hub request starts at ' + String(width) + 'px', async ({ page, watch }) => {
    await page.setViewportSize({ width, height: 740 });
    await page.clock.install();
    await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 320 ? 'light' : 'dark');
    await page.addInitScript(standInShell, { origin: HUB_ORIGIN, token: BEARER_TOKEN, port: 1234, linkKey: 'synthetic' });
    const { release, submissions } = await holdCleanup(page, 'receipt');
    release();
    await page.goto('/hosting/machines');
    const open = page.getByRole('button', { name: 'Clean up gpu-box' });
    await open.press('Enter');
    const dialog = page.getByRole('dialog', { name: 'Clean up gpu-box' });
    const networks = dialog.getByRole('checkbox', { name: /Unused networks/ });
    await networks.uncheck();
    await expect(dialog.getByText('Reading Docker usage…')).toHaveCount(0);
    const releaseToken = await holdTokenRead(page);
    const submit = dialog.getByRole('button', { name: 'Clean up', exact: true });
    const status = dialog.getByRole('status');
    await submit.press('Enter');
    await expect(status).toContainText('Waiting for the Hub');
    await page.clock.fastForward(12_000);
    await page.keyboard.press('Escape');
    await expect(dialog.getByRole('button', { name: 'Cancel' })).toBeDisabled();
    await expect(networks).toBeDisabled();
    const reviewing = width === 390;
    const machine = dialog.getByText(/Machine ID/);
    if (reviewing) {
      await dialog.getByRole('heading', { name: 'Clean up gpu-box' }).click();
      await expect(dialog).toBeFocused();
      await machine.scrollIntoViewIfNeeded();
      await expect(machine).toBeInViewport({ ratio: 1 });
    }
    await page.clock.fastForward(3000);
    await expect(status).toContainText('Closing won’t cancel cleanup');
    await expect(submit).toHaveCount(0);
    const close = dialog.getByRole('button', { name: 'Close', exact: true });
    await expect(close).toBeEnabled();
    if (reviewing) {
      await expect(dialog).toBeFocused();
      await expect(machine).toBeInViewport({ ratio: 1 });
    } else {
      await expect(status).toBeFocused();
      await expect(status).toHaveCSS('outline-style', 'solid');
      await expect(status).toBeInViewport({ ratio: 1 });
    }
    await page.screenshot({ path: test.info().outputPath('warning.png'), scale: 'css', animations: 'disabled' });
    await page.keyboard.press('Tab');
    await expect(close).toBeFocused();
    await page.screenshot({ path: test.info().outputPath('stalled.png'), scale: 'css', animations: 'disabled' });
    expect(submissions).toEqual([]);
    await page.keyboard.press('Enter');
    await expect(dialog).toHaveCount(0);
    await expect(open).toBeFocused();
    // Closing cannot cancel an authorized operation. Only the original selection may arrive later.
    const receiptResponse = page.waitForResponse(response => response.request().postData()?.includes('mutation HostingQueuePrune') === true);
    await releaseToken();
    await (await receiptResponse).finished();
    await expect.poll(() => submissions).toEqual([{ deviceId: receipt.deviceId, what: receipt.what }]);
    await expect(open).toBeFocused();
    expect(watch.pageErrors).toEqual([]);
  });
}

test('H106: reopening a stalled cleanup keeps one submission across Machines and Storage', async ({ page, watch }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.clock.install();
  await page.addInitScript(standInShell, { origin: HUB_ORIGIN, token: BEARER_TOKEN, port: 1234, linkKey: 'synthetic' });
  const { release, submissions } = await holdCleanup(page, 'receipt');
  release();
  await page.goto('/hosting/machines');
  const open = page.getByRole('button', { name: 'Clean up gpu-box' });
  await open.press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Clean up gpu-box' });
  const networks = dialog.getByRole('checkbox', { name: /Unused networks/ });
  const submit = dialog.getByRole('button', { name: 'Clean up', exact: true });
  const close = dialog.getByRole('button', { name: 'Close', exact: true });
  await networks.uncheck();
  await expect(dialog.getByText('Reading Docker usage…')).toHaveCount(0);
  const releaseToken = await holdTokenRead(page);
  await submit.press('Enter');
  await expect(dialog.getByRole('status')).toContainText('Waiting for the Hub');
  await page.clock.fastForward(15_000);
  await close.press('Enter');
  await expect(open).toBeFocused();
  await open.press('Enter');
  const expectPending = async () => {
    await expect(dialog.getByText(/Still waiting/)).toBeVisible();
    await expect(networks).toBeDisabled();
    await expect(networks).not.toBeChecked();
    await expect(submit).toHaveCount(0);
    await expect(close).toBeEnabled();
  };
  await expectPending();
  await page.screenshot({ path: test.info().outputPath('reopened.png'), scale: 'css', animations: 'disabled' });
  await close.press('Enter');
  await page.getByRole('link', { name: 'View storage' }).click();
  const storage = page.getByRole('button', { name: 'Review cleanup on gpu-box' });
  await storage.press('Enter');
  await expectPending();
  await page.screenshot({ path: test.info().outputPath('storage.png'), scale: 'css', animations: 'disabled' });
  expect(submissions).toEqual([]);
  await releaseToken();
  await expect(dialog.getByText(receipt.id)).toBeVisible();
  await expect(dialog.getByRole('status')).toBeFocused();
  await close.press('Enter');
  await expect(storage).toBeFocused();
  await storage.press('Enter');
  await expect(submit).toBeEnabled();
  await expect(networks).toBeChecked();
  expect(submissions).toEqual([{ deviceId: receipt.deviceId, what: receipt.what }]);
  expect(watch.pageErrors).toEqual([]);
});
