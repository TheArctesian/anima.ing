import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true });

const field = (key: string, label: string, pasted: boolean) => ({ key, label, secret: pasted, file: false, required: true, pasted, help: '', link: null, choices: [] });
const PROVIDER = {
  key: 'aws', name: 'Amazon Web Services', sizedByHand: false,
  fields: [
    field('access_key_id', 'Access key ID', true), field('secret_access_key', 'Secret access key', true),
    { ...field('region', 'Region', false), choices: [{ value: 'eu-central-1', label: 'Frankfurt (eu-central-1)' }] },
  ],
  setups: [{
    choice: null, page: 'https://console.aws.amazon.com/', steps: ['Sign in, and open CloudShell with its icon in the top bar.', 'Run the command.'],
    rights: ['ec2:DescribeInstances', 'ec2:RunInstances', 'pricing:GetProducts'], command: 'N=sample; aws iam create-user --user-name $N && ' + 'aws iam sample '.repeat(50),
  }],
};
const ACCOUNT = {
  id: 'a1', label: 'Studio', provider: { key: 'aws', name: 'Amazon Web Services', sizedByHand: false },
  state: 'CONNECTED', fault: null, currency: 'USD', monthlyLimit: null, mostServers: null, monthlyCost: 0, unpricedServers: 0,
};
const OPTIONS = { currency: 'USD', locations: [{ id: 'eu-central-1a', name: 'Frankfurt' }], types: [], images: [], sshKeys: [] };
/** Sample keys in the shape of the output of the command. */
const SHOWN = 'AKIASAMPLE\tsample-secret\n';

for (const [width, theme] of [[320, 'dark'], [390, 'light'], [1280, 'dark']] as const) {
  test.describe('CVM-036 at ' + String(width) + 'px ' + theme, () => {
    test.use({ viewport: { width, height: 800 }, hasTouch: width < 768 });
    test('one paste of the output connects the account and opens the first server', async ({ page, watch }, info) => {
      const sent: unknown[] = [];
      const answers = {
        CloudProviders: () => ({ cloudProviders: [PROVIDER] }), CloudServers: () => ({ cloudServers: [] }),
        CloudAccounts: () => ({ cloudAccounts: sent.length === 0 ? [] : [ACCOUNT] }), CloudAccountOptions: () => ({ cloudAccountOptions: OPTIONS }),
      };
      for (const [operation, answer] of Object.entries(answers)) {
        await onOperations(page, [operation], route => route.fulfill({ json: { data: answer() } }));
      }
      await onOperations(page, ['ConnectCloudAccount'], async route => {
        sent.push((route.request().postDataJSON() as { variables: unknown }).variables);
        await route.fulfill({ json: { data: { connectCloudAccount: { id: 'a1' } } } });
      });
      await page.addInitScript(value => { localStorage.setItem('anima.theme', value); }, theme);
      await page.goto('/devices');
      await page.getByRole('button', { name: 'Add device', exact: true }).click();
      await page.getByRole('button', { name: 'Server in your own cloud' }).click();
      await expect(page.getByRole('dialog')).toContainText('up to 10 at once');
      await page.screenshot({ path: info.outputPath('able.png'), scale: 'css', animations: 'disabled' });
      await page.getByRole('dialog').getByRole('link', { name: 'Connect account' }).click();
      await page.getByRole('button', { name: /Amazon Web Services/ }).click();
      const detail = page.getByRole('region', { name: 'Amazon Web Services', exact: true });
      const form = page.getByRole('dialog', { name: 'Connect Amazon Web Services' });
      await expect(form.getByRole('link', { name: 'Open Amazon Web Services' })).toHaveAttribute('href', 'https://console.aws.amazon.com/');
      await expect(form.getByText('pricing:GetProducts')).toBeVisible();
      await expect(form.getByLabel('Secret access key')).toHaveCount(0);
      await expect(form.getByRole('group', { name: 'Command' })).toHaveCount(0);
      await form.getByRole('button', { name: 'Show the command' }).click();
      await expect(form.getByRole('group', { name: 'Command' })).toContainText((PROVIDER.setups[0]?.command ?? '').trim());
      await form.getByRole('button', { name: 'Hide the command' }).click();
      const paste = form.getByLabel('What Amazon Web Services shows');
      await paste.scrollIntoViewIfNeeded();
      await page.screenshot({ path: info.outputPath('connect.png'), scale: 'css', animations: 'disabled' });
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
      await paste.evaluate((node, text) => {
        const clipboardData = new DataTransfer();
        clipboardData.setData('text/plain', text);
        node.dispatchEvent(new ClipboardEvent('paste', { clipboardData, bubbles: true, cancelable: true }));
      }, SHOWN);
      await expect(form).toBeHidden();
      await expect(detail.getByLabel('How many')).toBeVisible();
      expect(sent).toEqual([{ input: { provider: 'aws', label: '', credentials: [{ key: 'region', value: 'eu-central-1' }], replaces: null, pasted: SHOWN } }]);
      await expect(detail).not.toContainText('sample-secret');
      await page.screenshot({ path: info.outputPath('first.png'), scale: 'css', animations: 'disabled' });
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
