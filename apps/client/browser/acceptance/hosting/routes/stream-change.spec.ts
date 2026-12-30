import type { Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

async function mockRouteTargets(page: Page) {
  const devices = { edges: [{ node: { id: 'device-atlas', name: 'atlas', ssh: { enabled: true } } }] };
  const containers = [{
    id: '1'.repeat(64), name: 'gateway', managedApplicationId: 'app-gateway', composeProject: 'gateway',
    ports: ['0.0.0.0:993->993/tcp', '0.0.0.0:1194->1194/udp'],
  }];
  let writes = 0;
  await onOperations(page, ['ApplicationRoutes'], route => route.fulfill({ json: { data: { applicationRoutes: [], devices } } }));
  await onOperations(page, ['RouteMachines'], route => route.fulfill({ json: { data: { devices } } }));
  await onOperations(page, ['Containers'], route => route.fulfill({ json: { data: { containers } } }));
  await onOperations(page, ['AddApplicationRoute'], route => {
    writes++;
    return route.abort();
  });
  return () => writes;
}

test.use({ signedIn: true, viewport: { width: 1280, height: 900 }, reducedMotion: 'reduce' });

test('H110: switching a public stream to UDP by keyboard requires a fresh port and protocol', async ({ page, watch }, info) => {
  const writes = await mockRouteTargets(page);
  await page.goto('/hosting/routes');
  await page.getByRole('button', { name: 'Add a route', exact: true }).press('Enter');
  const radio = (name: string) => page.getByRole('radio', { name, exact: true });
  const protocol = page.getByLabel('Protocol', { exact: true });
  const review = page.getByRole('button', { name: 'Review route' });
  const shot = (name: string) => page.screenshot({ path: info.outputPath(name + '.png'), scale: 'css', animations: 'disabled' });

  await radio('TCP stream').press('Space');
  await page.getByRole('radio', { name: /TCP port 993/ }).press('Space');
  await page.getByLabel('Name', { exact: true }).fill('gateway.example.test');
  await page.getByLabel('Port of the hub', { exact: true }).fill('9993');
  await radio('Public').press('Space');
  await protocol.selectOption('imaps');
  await review.press('Enter');
  const tcp = page.getByRole('region', { name: 'Review TCP stream' });
  await expect(tcp).toContainText('imaps');
  await page.getByRole('button', { name: 'Back to edit' }).press('Enter');
  await expect(radio('TCP stream')).toBeFocused();
  await page.keyboard.press('ArrowRight');
  await expect(radio('UDP stream')).toBeFocused();
  await expect(radio('UDP stream')).toBeChecked();
  await expect(radio('Public')).toBeChecked();
  await expect(protocol).toHaveValue('');
  const udp = page.getByRole('radio', { name: /UDP port 1194/ });
  await expect(udp).not.toBeChecked();
  await review.press('Enter');
  const status = page.getByRole('status');
  await expect(status.filter({ hasText: 'Choose a port of the application.' })).toBeVisible();
  await udp.press('Space');
  await review.press('Enter');
  const warning = status.filter({ hasText: 'A public stream needs a protocol.' });
  await expect(warning).toBeInViewport({ ratio: 1 });
  await expect(page.getByRole('button', { name: 'Add route', exact: true })).toHaveCount(0);
  await shot('missing-protocol');

  await protocol.selectOption('openvpn');
  await review.press('Enter');
  const panel = page.getByRole('region', { name: 'Review UDP stream' });
  await expect(panel.getByRole('heading')).toBeFocused();
  for (const text of ['gateway.example.test', 'Public · internet', '9993', '1194', 'openvpn']) {
    await expect(panel.getByText(text, { exact: true })).toBeVisible();
  }
  await expect(panel).not.toContainText('imaps');
  await expect(panel).toContainText('UDP requires a direct network path');
  await shot('udp-review');
  await page.getByRole('button', { name: 'Back to edit' }).press('Enter');
  await expect(radio('UDP stream')).toBeFocused();
  await page.getByRole('button', { name: 'Cancel', exact: true }).press('Enter');
  await expect(page.getByRole('button', { name: 'Add a route', exact: true })).toBeVisible();
  expect(writes()).toBe(0);
  expect(watch.pageErrors).toEqual([]);
});
