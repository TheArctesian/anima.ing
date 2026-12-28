import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { DEVICE_IDS } from '../../screens';
import { checkLayout } from './network-inventory';

const privateName = 'tracks_restricted_database_replication_network';

export async function retryWithMemberships(page: Page) {
  const common = { containers: ['tracks-app-1'], driver: 'bridge', scope: 'local' };
  const containerNetworks = [
    { ...common, id: 'a'.repeat(64), name: 'tracks_default', internal: false },
    { ...common, id: 'b'.repeat(64), name: 'tracks_shadow', internal: true, containers: ['tracks-app-10'] },
    { ...common, id: 'c'.repeat(64), name: privateName, internal: true },
  ];
  let reads = 0;
  await page.route(HUB_ORIGIN + '/graphql', route => {
    const wire = route.request().postDataJSON() as { query: string; variables: unknown };
    if (!wire.query.includes('query ContainerNetworks')) return route.fallback();
    expect(wire.variables).toEqual({ deviceId: DEVICE_IDS.nas });
    if (++reads === 1) {
      return route.fulfill({ json: { errors: [{ message: 'Networks unavailable.', extensions: { code: 'CONFLICT' } }] } });
    }
    return route.fulfill({ json: { data: { containerNetworks } } });
  });
  return () => reads;
}

async function checkKeyboardFocus(target: Locator) {
  await expect(target).toBeFocused();
  await expect(target).toHaveCSS('outline-style', 'solid');
  await expect(target).toHaveCSS('outline-width', '2px');
  await expect(target).toBeInViewport({ ratio: 1 });
}

export async function checkMemberships(dialog: Locator, touch: boolean) {
  const networks = dialog.getByRole('region', { name: 'Networks' });
  await expect(networks.getByRole('alert')).toHaveText('Networks unavailable.');
  const retry = networks.getByRole('button', { name: 'Read again' });
  const close = dialog.getByRole('button', { name: 'Close', exact: true });
  await retry.scrollIntoViewIfNeeded();
  await expect(retry).toBeInViewport({ ratio: 1 });
  await expect(retry).toBeEnabled();
  await checkLayout(dialog, close, retry, touch);
  if (touch) await retry.tap({ trial: true });
  // Navigate from the dialog or Close. Direct locator focus can preserve touch modality in Firefox.
  const keyboard = dialog.page().keyboard;
  await keyboard.press('Tab');
  await checkKeyboardFocus(retry);
  await keyboard.press('Enter');
  const rows = networks.getByRole('listitem');
  await expect(rows).toHaveCount(2);
  await checkKeyboardFocus(networks.getByRole('heading'));
  await dialog.page().screenshot({ path: test.info().outputPath('loaded-focus.png'), scale: 'css', animations: 'disabled' });
  await expect(networks.getByRole('alert')).toHaveCount(0);
  await expect(networks).not.toContainText('tracks_shadow');
  const external = rows.filter({ hasText: 'tracks_default' });
  await expect(external).toContainText('bridge · local');
  await expect(external).not.toContainText('Internal');
  const internal = rows.filter({ hasText: privateName });
  await expect(internal).toContainText('bridge · local · Internal');
  await internal.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await expect(internal).toBeInViewport({ ratio: 1 });
  await expect(close).toBeEnabled();
  await expect(close).toBeInViewport({ ratio: 1 });
  for (const target of [dialog, networks, external, internal]) {
    expect(await target.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
  }
  await dialog.page().screenshot({ path: test.info().outputPath('internal.png'), scale: 'css', animations: 'disabled' });
  await keyboard.press('Tab');
  await checkKeyboardFocus(close);
}
