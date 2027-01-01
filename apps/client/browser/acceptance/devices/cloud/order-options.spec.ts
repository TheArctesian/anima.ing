import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true });

const accounts = ['Studio', 'Lab'].map(label => ({
  id: label.toLowerCase(), label, provider: { key: 'hetzner', name: 'Hetzner Cloud', sizedByHand: false },
  state: 'CONNECTED', fault: null, currency: 'EUR', monthlyLimit: null, mostServers: null, monthlyCost: 0, unpricedServers: 0,
}));

const options = (account: string) => ({
  currency: 'EUR', locations: [{ id: 'fsn1', name: 'Falkenstein' }],
  types: [{ id: 'cx23', name: 'CX23', cores: 2, memoryMb: 4096, diskGb: 40, prices: [{ location: 'fsn1', hourly: null, monthly: 4 }] }],
  images: ['Ubuntu 24.04', 'Debian 13', 'Fedora 42', 'Alpine'].map(name => ({ id: name, name, location: null })),
  sshKeys: [{ id: account + '-id', name: account + ' laptop' }],
});

async function syntheticOrders(page: Page) {
  const orders: unknown[] = [];
  const reads = {
    CloudAccounts: { cloudAccounts: accounts }, CloudServers: { cloudServers: [] },
    CloudServersPlan: { cloudServersPlan: { order: 'o1', names: ['server'], monthlyEach: 4, monthly: 4, refusal: null, account: accounts[0] } },
  };
  for (const [operation, data] of Object.entries(reads)) {
    await onOperations(page, [operation], route => route.fulfill({ json: { data } }));
  }
  await onOperations(page, ['CloudAccountOptions'], route => {
    const { account } = (route.request().postDataJSON() as { variables: { account: string } }).variables;
    return route.fulfill({ json: { data: { cloudAccountOptions: options(account) } } });
  });
  await onOperations(page, ['CreateCloudServer'], route => {
    orders.push((route.request().postDataJSON() as { variables: { input: unknown } }).variables.input);
    return route.fulfill({ json: { data: { createCloudServer: { id: 's1' } } } });
  });
  return orders;
}

for (const [width, theme] of [[390, 'light'], [1280, 'dark']] as const) {
  const touch = width === 390;
  test.describe('CVM-035 order options at ' + String(width) + 'px ' + theme, () => {
    test.use({ viewport: { width, height: 800 }, hasTouch: touch });
    test('switch account, keep a non-default system and submit only the new account key', async ({ page, watch }, info) => {
      const orders = await syntheticOrders(page);
      await page.addInitScript(value => { localStorage.setItem('anima.theme', value); }, theme);
      await page.goto('/devices');
      const activate = (control: Locator) => touch ? control.tap() : control.press('Enter');
      await activate(page.getByRole('button', { name: 'Add device', exact: true }));
      await activate(page.getByRole('button', { name: 'Server in your own cloud' }));
      const dialog = page.getByRole('dialog', { name: 'Your cloud servers' });
      const button = (name: string) => dialog.getByRole('button', { name, exact: true });
      const radio = (name: string) => dialog.getByRole('radio', { name, exact: true });
      const select = (control: Locator) => touch ? control.tap() : control.press('Space');
      await activate(button('New server'));
      const account = dialog.getByRole('radiogroup', { name: 'Account' });
      await expect(account.getByRole('radio', { name: 'Studio' })).toBeChecked();
      await activate(button('SSH key: No SSH key'));
      await select(radio('studio laptop'));
      await expect(button('SSH key: studio laptop')).toHaveAttribute('aria-expanded', 'true');
      if (touch) await radio('Lab').tap();
      else await radio('Studio').press('ArrowRight');
      await expect(radio('Lab')).toBeChecked();
      await expect(radio('Studio')).not.toBeChecked();
      await expect(button('SSH key: No SSH key')).toBeVisible();
      await activate(button('SSH key: No SSH key'));
      await expect(radio('studio laptop')).toHaveCount(0);
      await select(radio('lab laptop'));
      await activate(button('Automatic delete: Never'));
      await expect(button('SSH key: lab laptop')).toHaveAttribute('aria-expanded', 'false');
      await select(radio('When idle for 1 hour'));
      await expect(dialog.getByText(/Idle is under 5 percent/)).toBeVisible();
      const systems = dialog.getByRole('radiogroup', { name: 'System' });
      await expect(systems.getByRole('radio')).toHaveCount(2);
      await activate(systems.getByRole('button', { name: 'All 4' }));
      await select(radio('Alpine'));
      await activate(systems.getByRole('button', { name: 'Fewer' }));
      await expect(radio('Alpine')).toBeChecked();
      await expect(radio('Fedora 42')).toHaveCount(0);
      await expect(radio('When idle for 1 hour')).toBeChecked();
      await expect(dialog.getByRole('textbox', { name: 'Name', exact: true })).toHaveValue('server');
      await page.screenshot({ path: info.outputPath('order-options.png'), animations: 'disabled', scale: 'css' });
      expect(await dialog.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
      expect(orders).toEqual([]);
      await activate(button('Make server'));
      await expect(button('New server')).toBeVisible();
      expect(orders).toEqual([{
        account: 'lab', name: 'server', location: 'fsn1', type: 'cx23', image: 'Alpine',
        sshKeys: ['lab-id'], end: { deleteAfterHours: null, idleMinutes: 60 },
      }]);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
