import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, timezoneId: 'America/New_York' });

const PROVIDER = {
  key: 'hetzner', name: 'Hetzner Cloud', sizedByHand: false,
  fields: [{ key: 'token', label: 'API token', secret: true, file: false, required: true, pasted: true, help: '', link: null, choices: [] }],
  setups: [{ choice: null, page: 'https://console.hetzner.com/projects', steps: ['Copy the token.'], rights: ['Read & Write'], command: null }],
};
const ACCOUNT = {
  id: 'a1', label: 'Hetzner Cloud', provider: { key: 'hetzner', name: 'Hetzner Cloud', sizedByHand: false },
  state: 'CONNECTED', fault: null, currency: 'EUR', monthlyLimit: null, mostServers: 10, monthlyCost: 0, unpricedServers: 0,
};
const type = (id: string, memoryMb: number, monthly: number) => ({
  id, name: id.toUpperCase(), cores: 2, memoryMb, diskGb: 40, prices: ['fsn1', 'ash'].map(location => ({ location, hourly: null, monthly })),
});
const OPTIONS = {
  currency: 'EUR', locations: [{ id: 'fsn1', name: 'Falkenstein' }, { id: 'ash', name: 'Ashburn, VA' }],
  types: [type('cx13', 512, 2), type('cx23', 4096, 5), type('cx33', 8192, 9), type('cx43', 16_384, 20)],
  images: ['Debian 13', 'Ubuntu 24.04', 'Ubuntu 26.04'].map(name => ({ id: name, name, location: null })), sshKeys: [],
};
const PLAN = { order: 'o1', names: ['server-2'], monthlyEach: 5, monthly: 5, refusal: null, account: { currency: 'EUR', monthlyLimit: null } };

for (const [width, theme] of [[320, 'dark'], [390, 'light'], [1280, 'dark']] as const) {
  test.describe('CVM-035 at ' + String(width) + 'px ' + theme, () => {
    test.use({ viewport: { width, height: 800 }, hasTouch: width < 768 });
    test('after the paste of a token, one press orders a server and nothing is typed', async ({ page, watch }, info) => {
      let connected = false;
      const orders: unknown[] = [];
      const answers = {
        CloudProviders: () => ({ cloudProviders: [PROVIDER] }), CloudServers: () => ({ cloudServers: [] }),
        CloudAccounts: () => ({ cloudAccounts: connected ? [ACCOUNT] : [] }), CloudAccountOptions: () => ({ cloudAccountOptions: OPTIONS }),
        CloudServersPlan: () => ({ cloudServersPlan: PLAN }),
      };
      for (const [operation, answer] of Object.entries(answers)) {
        await onOperations(page, [operation], route => route.fulfill({ json: { data: answer() } }));
      }
      await onOperations(page, ['ConnectCloudAccount'], route => {
        connected = true;
        return route.fulfill({ json: { data: { connectCloudAccount: { id: 'a1' } } } });
      });
      await onOperations(page, ['CreateCloudServer'], route => {
        orders.push((route.request().postDataJSON() as { variables: { input: unknown } }).variables.input);
        return route.fulfill({ json: { data: { createCloudServer: { id: 's1' } } } });
      });
      await page.addInitScript(value => { localStorage.setItem('anima.theme', value); }, theme);
      await page.goto('/settings#settings-integrations');
      await page.getByRole('button', { name: /Hetzner Cloud/ }).click();
      const detail = page.getByRole('region', { name: 'Hetzner Cloud', exact: true });
      const form = page.getByRole('dialog', { name: 'Connect Hetzner Cloud' });
      await expect(form.getByRole('link', { name: 'Open Hetzner Cloud' })).toBeVisible();
      await page.screenshot({ path: info.outputPath('connect.png'), scale: 'css', animations: 'disabled' });
      await form.getByLabel('API token').evaluate((node: HTMLInputElement) => {
        const clipboardData = new DataTransfer();
        clipboardData.setData('text/plain', 'sample-token');
        node.dispatchEvent(new ClipboardEvent('paste', { clipboardData, bubbles: true, cancelable: true }));
      });
      await expect(form).toBeHidden();
      await expect(detail.getByRole('textbox', { name: 'Name', exact: true })).toHaveValue('server-2');
      await expect(detail.getByText('EUR 5.00 a month')).toBeVisible();
      const make = detail.getByRole('button', { name: 'Make server' });
      const onTop = await make.evaluate(node => {
        const box = node.getBoundingClientRect();
        return [box.top + 2, box.bottom - 2].every(y => node.contains(document.elementFromPoint(box.left + box.width / 2, y)));
      });
      expect(onTop, 'the button needs no scroll, and no bar covers it').toBe(true);
      await page.screenshot({ path: info.outputPath('filled.png'), scale: 'css', animations: 'disabled' });
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
      expect(orders, 'nothing is ordered before the press').toEqual([]);
      await make.scrollIntoViewIfNeeded();
      await detail.getByRole('radio', { name: /Ubuntu 26.04/ }).scrollIntoViewIfNeeded();
      await page.screenshot({ path: info.outputPath('filled-end.png'), scale: 'css', animations: 'disabled' });
      await make.click();
      await expect(detail.getByRole('button', { name: 'New server' })).toBeVisible();
      expect(orders).toEqual([{
        account: 'a1', name: 'server-2', location: 'ash', type: 'cx23', image: 'Ubuntu 26.04', sshKeys: [], end: { deleteAfterHours: null, idleMinutes: null },
      }]);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
