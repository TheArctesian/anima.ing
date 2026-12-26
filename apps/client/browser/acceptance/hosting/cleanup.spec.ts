import { expect, test } from '../../test-hub';
import { DEVICE_IDS } from '../screens';
import { HUB_ORIGIN } from '../../synthetic/access';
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
