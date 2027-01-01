import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { onOperations } from '../../../gallery/steps';

test.use({ signedIn: true });

const ACCOUNT = {
  id: 'a1', label: 'Studio', provider: { key: 'hetzner', name: 'Hetzner Cloud', sizedByHand: false },
  state: 'CONNECTED', fault: null, currency: 'EUR', monthlyLimit: null, mostServers: null, monthlyCost: 0, unpricedServers: 0,
};
const OPTIONS = {
  currency: 'EUR', locations: [{ id: 'fsn1', name: 'Falkenstein' }],
  types: [{ id: 'cx23', name: 'CX23', cores: 2, memoryMb: 4096, diskGb: 40, prices: [{ location: 'fsn1', hourly: null, monthly: 4 }] }],
  images: [{ id: 'ubuntu', name: 'Ubuntu 24.04', location: null }], sshKeys: [],
};
const NAMES = ['web-1', 'web-2', 'web-3'];
const PLAN = { order: 'o1', names: NAMES, monthlyEach: 4, monthly: 12, refusal: null, account: { currency: 'EUR', monthlyLimit: null } };
const line = (name: string, refused: boolean) => ({
  name, state: refused ? 'REFUSED' : 'ORDERED', fault: refused ? 'Hetzner Cloud says: the place is full.' : null,
  server: refused ? null : { id: name, state: 'JOINED', fault: null, takesInstall: false, device: { id: 'd-' + name } },
});

/** A cloud that has no place for the last server until the person tries again. */
async function syntheticCloud(page: Page) {
  const sent: string[] = [];
  const reads = {
    CloudAccounts: { cloudAccounts: [ACCOUNT] }, CloudServers: { cloudServers: [] },
    CloudAccountOptions: { cloudAccountOptions: OPTIONS }, CloudServersPlan: { cloudServersPlan: PLAN },
  };
  for (const [operation, answer] of Object.entries(reads)) {
    await onOperations(page, [operation], route => route.fulfill({ json: { data: answer } }));
  }
  for (const operation of ['CreateCloudServers', 'RetryCloudServers'] as const) {
    const field = operation === 'CreateCloudServers' ? 'createCloudServers' : 'retryCloudServers';
    await onOperations(page, [operation], async route => {
      sent.push(operation);
      await route.fulfill({ json: { data: { [field]: { id: 'o1' } } } });
    });
  }
  await onOperations(page, ['CloudServersOrder'], route => {
    const full = !sent.includes('RetryCloudServers');
    return route.fulfill({ json: { data: { cloudServersOrder: { id: 'o1', lines: NAMES.map(name => line(name, full && name === 'web-3')) } } } });
  });
  return sent;
}

async function capture(dialog: Locator, name: string) {
  await dialog.page().screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
  expect.soft(await dialog.locator('.body').first().evaluate(node => node.scrollWidth - node.clientWidth), name).toBeLessThanOrEqual(1);
}

for (const [width, theme] of [[320, 'dark'], [390, 'light'], [1280, 'dark']] as const) {
  test.describe('CVM-034 at ' + String(width) + 'px ' + theme, () => {
    test.use({ viewport: { width, height: width === 320 ? 640 : 800 }, hasTouch: width < 768 });
    test('confirm the total of three servers, then try again only the one that was refused', async ({ page, watch }) => {
      const sent = await syntheticCloud(page);
      await page.addInitScript(value => { localStorage.setItem('anima.theme', value); }, theme);
      await page.goto('/devices');
      await page.getByRole('button', { name: 'Add device', exact: true }).click();
      await page.getByRole('button', { name: 'Server in your own cloud' }).click();
      const dialog = page.getByRole('dialog', { name: 'Your cloud servers' });
      const button = (name: string) => dialog.getByRole('button', { name, exact: true });
      await button('New server').click();
      await dialog.getByLabel('How many').fill('3');
      await dialog.getByRole('textbox', { name: 'Name', exact: true }).fill('web');
      await expect(dialog.getByText('EUR 12.00 a month')).toBeVisible();
      await capture(dialog, 'order');
      await button('See the total').click();
      await expect(dialog.getByRole('list', { name: 'Names of the servers' })).toContainText('EUR 12.00');
      expect(sent, 'nothing is ordered before the yes').toEqual([]);
      await capture(dialog, 'total');
      await button('Make 3 servers for EUR 12.00 a month').click();
      const made = dialog.getByRole('list', { name: 'Servers of this order' });
      await expect(made).toContainText('Not made: Hetzner Cloud says: the place is full.');
      await capture(dialog, 'refused');
      await button('Try again').click();
      await expect(made).not.toContainText('Not made');
      expect(sent).toEqual(['CreateCloudServers', 'RetryCloudServers']);
      await button('Done').click();
      await expect(button('New server')).toBeVisible();
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
