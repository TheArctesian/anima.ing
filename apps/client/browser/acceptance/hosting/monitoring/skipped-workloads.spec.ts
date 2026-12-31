import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';

const id = DEVICE_IDS.gpuBox;
const problem = 'Anima holds no SSH credential for this device.';

test.use({ signedIn: true, reducedMotion: 'reduce' });

for (const [width, theme] of [[390, 'dark'], [1280, 'light']] as const) {
  test.describe('Machine workload jump at ' + String(width) + 'px', () => {
    const phone = width === 390;
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });

    test('H70: an online machine with no SSH credential skips Docker reads and explains unavailable applications', async ({ page, hub, watch }, info) => {
      await page.addInitScript(mode => localStorage.setItem('anima.theme', mode), theme);
      await onOperations(page, ['HostingModelCopies'], route => route.fulfill({ json: { data: { modelCopies: [] } } }));
      await onOperations(page, ['HostingFoundModels'], route => route.fulfill({ json: { data: { foundModels: [] } } }));
      const devices = { edges: [{ node: { id, name: 'gpu-box' } }], pageInfo: { hasNextPage: false, endCursor: null } };
      await onOperations(page, ['ApplicationRoutes'], route => route.fulfill({ json: { data: { applicationRoutes: [], devices } } }));
      await page.goto('/hosting/machines/' + id);
      const header = page.locator('header').filter({ has: page.getByRole('heading', { name: 'gpu-box', exact: true }) });
      await expect(header.getByText('Up', { exact: true })).toBeVisible();
      const readiness = page.getByRole('region', { name: 'Hosting readiness' });
      await expect(readiness.getByText(problem, { exact: true })).toBeVisible();
      await expect(readiness.getByText('Not checked', { exact: true })).toBeVisible();
      const ssh = readiness.getByRole('link', { name: 'Open SSH settings' });
      await expect(ssh).toHaveAttribute('href', '/devices/' + id + '?tab=settings&section=ssh');
      await page.evaluate(() => document.fonts.ready);
      await expect(ssh).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: info.outputPath('readiness.png'), scale: 'css' });

      const workloads = page.getByRole('navigation', { name: 'Workloads' });
      await expect(workloads.locator('strong')).toHaveText(['Unavailable', '0', 'Unavailable', '0']);
      const apps = workloads.getByRole('link', { name: /Applications/ });
      await expect(apps).toHaveAttribute('href', '#machine-applications');
      await workloads.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
      const cpu = page.getByRole('meter', { name: 'CPU', exact: true });
      await expect(cpu).toHaveAttribute('aria-valuenow', '18.5');
      await expect(cpu).toHaveAttribute('aria-valuetext', '19 %');
      await expect(cpu).toBeInViewport({ ratio: 1 });
      if (!phone) {
        await workloads.getByRole('link', { name: 'Check model fit here' }).focus();
        await page.keyboard.press(info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
        await expect(apps).toBeFocused();
        await expect(apps).toHaveCSS('outline-style', 'solid');
      }
      await expect(apps).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: info.outputPath('workloads.png'), scale: 'css' });
      if (phone) await apps.tap();
      else await page.keyboard.press('Enter');

      await expect(page).toHaveURL('/hosting/machines/' + id + '#machine-applications');
      const section = page.getByRole('region', { name: 'Applications', exact: true });
      await expect(section.getByRole('heading', { name: 'Applications', exact: true })).toBeFocused();
      await expect(section.getByText(problem, { exact: true })).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: info.outputPath('applications.png'), scale: 'css' });
      for (const operation of ['Containers', 'ContainersWithUsage', 'ContainerStorage']) {
        expect(hub.recording.where({ operation })).toHaveLength(0);
      }
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
