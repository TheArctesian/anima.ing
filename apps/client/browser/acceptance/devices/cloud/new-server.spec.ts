import { onOperations } from '../../../gallery/steps';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { expect, test } from '../../../test-hub';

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
const PLAN = { order: 'o1', names: ['server-1'], monthlyEach: 4, monthly: 4, refusal: null, account: { currency: 'EUR', monthlyLimit: null } };

for (const [width, theme] of [[320, 'light'], [390, 'dark'], [768, 'dark'], [1024, 'light'], [1440, 'dark']] as const) {
  const phone = width < 768;
  for (const connected of [true, false]) {
    for (const empty of [true, false]) {
      const scene = `${connected ? 'an account' : 'no account'} and ${empty ? 'no device' : 'devices'}`;
      test(`CVM-035 at ${String(width)}px: New server with ${scene}`, async ({ page, context, watch }, info) => {
        if (empty) await (await installSyntheticHub(context, { fixtures: loaded => ({ ...loaded, devices: [], checks: [], sessions: [], metrics: [] }) })).signIn();
        await page.setViewportSize({ width, height: phone ? 800 : 900 });
        await page.addInitScript(value => { localStorage.setItem('anima.theme', value); }, theme);
        const answers = {
          CloudAccounts: { cloudAccounts: connected ? [ACCOUNT] : [] }, CloudServers: { cloudServers: [] },
          CloudAccountOptions: { cloudAccountOptions: OPTIONS }, CloudServersPlan: { cloudServersPlan: PLAN },
        };
        for (const [operation, answer] of Object.entries(answers)) {
          await onOperations(page, [operation], route => route.fulfill({ json: { data: answer } }));
        }
        const read = page.waitForResponse(response => response.request().postData()?.includes('query CloudAccounts') ?? false);
        await page.goto('/devices');
        await read;
        const shot = (name: string) => page.screenshot({ path: info.outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
        const add = page.getByRole('button', { name: 'Add device', exact: true });
        await expect(add.first()).toBeVisible();
        if (empty) await expect(page.getByText('make a server in your own cloud account')).toBeVisible();
        // The phone has one add button in its head.
        const shown = (empty ? 1 : 0) + (connected && !phone ? 1 : 0);
        const make = page.getByRole('button', { name: 'New server', exact: true });
        await expect(make).toHaveCount(shown);
        if (connected && !phone) {
          const middle = (target: typeof make) => target.evaluate(node => { const box = node.getBoundingClientRect(); return box.top + box.height / 2; });
          const title = await middle(page.getByRole('heading', { name: 'Devices', level: 1 }));
          expect(Math.abs(title - await middle(make.first())), 'the title and its buttons are on one line').toBeLessThan(6);
        }
        await shot('page');
        expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);

        await add.first().click();
        const choices = page.getByRole('dialog', { name: 'Add device' });
        await expect(choices.getByRole('button', { name: 'Import a server' })).toBeVisible();
        await expect(choices.getByRole('button', { name: 'Your cloud servers' })).toHaveCount(connected ? 1 : 0);
        await shot('choices');
        const cloud = page.getByRole('dialog', { name: 'Your cloud servers' });
        if (shown === 0) {
          await choices.getByRole('button', { name: 'New server in your cloud' }).click();
        } else {
          await page.keyboard.press('Escape');
          await expect(choices).toBeHidden();
          await make.first().click();
        }
        if (connected) await expect(cloud.getByRole('textbox', { name: 'Name', exact: true })).toHaveValue('server-1');
        else await expect(cloud.getByRole('link', { name: 'Connect account' })).toBeVisible();
        await shot('opened');
        expect(watch.pageErrors).toEqual([]);
      });
    }
  }
}
