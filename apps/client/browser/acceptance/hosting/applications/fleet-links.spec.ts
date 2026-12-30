import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';
import { onOperations } from '../../../gallery/steps';
import inventory from '../../../../../../crates/anima-cli/tests/it/containers/routes.json' with { type: 'json' };

const deviceId = DEVICE_IDS.gpuBox;
const [sample] = inventory.routes;
if (!sample) throw new Error('Missing route fixture');
const route = { ...sample, deviceId };
const details = '/hosting/routes?route=' + route.id;
const machine = '/hosting/machines/' + deviceId;

for (const width of [320, 390]) {
  test.describe('Application connections at ' + String(width), () => {
    test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', viewport: { width, height: 740 } });
    test('H129: keyboard and touch open the matching machine and route from application details', async ({ page, watch }) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), width === 320 ? 'dark' : 'light');
      let routeReads = 0;
      await onOperations(page, ['Containers'], request => {
        const { variables } = request.request().postDataJSON() as { variables: { deviceId: string } };
        if (variables.deviceId !== deviceId) return request.fallback();
        const containers = [{ id: 'a'.repeat(64), name: 'photos', image: 'example/photos:1', state: 'RUNNING', health: 'NONE',
          status: 'Up', ports: ['0.0.0.0:2283->2283/tcp'], managedApplicationId: route.applicationId, composeProject: 'photos',
          createdAt: null, composeFiles: [], composeWorkingDir: null, composeAdopted: null, composeAdoptedFiles: [],
          composeAdoptedWorkingDir: null, composeService: 'web', composeProjectState: 'RUNNING', actionsAvailable: false }];
        return request.fulfill({ json: { data: { containers } } });
      });
      await onOperations(page, ['ApplicationRoutes'], request => {
        routeReads += 1;
        return request.fulfill({ json: { data: {
          applicationRoutes: [route, { ...route, id: 'other', name: 'wrong.example.test', deviceId: DEVICE_IDS.nas }],
          devices: { edges: [{ node: { id: deviceId, name: 'gpu-box' } }] },
        } } });
      });
      await page.goto('/hosting');
      const open = page.getByRole('button', { name: 'photos on gpu-box', exact: true });
      await expect(open).toBeVisible();
      await open.press('Enter');
      const sheet = page.getByRole('dialog', { name: 'photos' });
      const host = sheet.getByRole('link', { name: /^gpu-box ·/ });
      const inspect = sheet.getByRole('link', { name: 'Inspect ' + route.name });
      await expect(host).toHaveAttribute('href', machine);
      await expect(inspect).toHaveAttribute('href', details);
      await expect(sheet.getByRole('link', { name: /Inspect wrong/ })).toHaveCount(0);
      await host.focus();
      await page.keyboard.press('Tab');
      await expect(inspect).toBeFocused();
      for (const link of [host, inspect]) {
        await expect.poll(() => link.evaluate(node => {
          const { x, width, height, top, bottom } = node.getBoundingClientRect();
          return height >= 44 && [top + 2, bottom - 2].every(y => node.contains(document.elementFromPoint(x + width / 2, y)));
        })).toBe(true);
      }
      await page.evaluate(() => document.fonts.ready);
      expect(routeReads).toBe(1);
      await page.screenshot({ path: test.info().outputPath('connections.png'), scale: 'css', animations: 'disabled' });
      if (width === 320) {
        await page.keyboard.press('Enter');
        await expect(page).toHaveURL(details);
        await expect(page.getByRole('dialog', { name: route.name })).toBeVisible();
      } else {
        await host.tap();
        await expect(page).toHaveURL(machine);
        await expect(page.getByRole('heading', { name: 'gpu-box', exact: true })).toBeVisible();
      }
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
