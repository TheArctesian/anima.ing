import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true });

const COMMAND = 'echo synthetic-cloud-setup';
const PROVIDER = {
  key: 'aws', name: 'Amazon Web Services', sizedByHand: false,
  fields: ['Access key ID', 'Secret access key'].map((label, index) => ({
    key: index === 0 ? 'access_key_id' : 'secret_access_key',
    label, secret: true, file: false, required: true, pasted: true, help: '', link: null, choices: [],
  })),
  setups: [{
    choice: null, page: 'https://provider.invalid/', steps: ['Sign in.', 'Run the command.'],
    rights: ['ec2:DescribeInstances'], command: COMMAND,
  }],
};

async function setup(page: Page, theme: string) {
  await page.addInitScript(value => {
    localStorage.setItem('anima.theme', value);
    let attempts = 0;
    Object.defineProperty(navigator, 'clipboard', { value: {
      readText: () => Promise.reject(new DOMException('Denied', 'NotAllowedError')),
      writeText(text: string) {
        attempts++;
        if (attempts === 1) return Promise.reject(new DOMException('Denied', 'NotAllowedError'));
        sessionStorage.setItem('synthetic-copy', text);
        return Promise.resolve();
      },
    } });
  }, theme);
  const reads = {
    CloudProviders: { cloudProviders: [PROVIDER] }, CloudServers: { cloudServers: [] }, CloudAccounts: { cloudAccounts: [] },
  };
  for (const [operation, data] of Object.entries(reads)) {
    await onOperations(page, [operation], route => route.fulfill({ json: { data } }));
  }
  let writes = 0;
  await onOperations(page, ['ConnectCloudAccount'], route => {
    writes++;
    return route.abort();
  });
  await page.goto('/devices');
  await page.getByRole('button', { name: 'Add device', exact: true }).click();
  await page.getByRole('button', { name: 'Server in your own cloud' }).click();
  return () => writes;
}

for (const [width, theme] of [[320, 'dark'], [390, 'light'], [1280, 'dark']] as const) {
  const phone = width < 768;
  test.describe('CVM-036 clipboard recovery at ' + String(width) + 'px ' + theme, () => {
    test.use({ viewport: { width, height: 800 }, hasTouch: phone });
    test('recover from denied copy and focus manual paste without submitting', async ({ page, watch }, info) => {
      const activate = (control: Locator) => phone ? control.tap() : control.press('Enter');
      const writes = await setup(page, theme);
      const connect = page.getByRole('dialog').getByRole('link', { name: 'Connect account' });
      await expect(connect).toHaveAttribute('href', /\/settings#settings-integrations$/);
      await activate(connect);
      await activate(page.getByRole('button', { name: /Amazon Web Services/ }));
      const form = page.getByRole('dialog', { name: 'Connect Amazon Web Services' });
      const link = form.getByRole('link', { name: 'Open Amazon Web Services' });
      await expect(link).toHaveAttribute('href', 'https://provider.invalid/');
      await expect(link).toHaveAttribute('target', '_blank');
      await expect(link).toHaveAttribute('rel', 'noopener noreferrer');
      const button = (name: string) => form.getByRole('button', { name, exact: true });
      const copy = button('Copy command');
      if (phone) {
        await expect.poll(() => link.evaluate(el => el.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
      } else {
        await link.focus();
        await page.keyboard.press('Tab');
        await expect(copy).toBeFocused();
      }
      await expect(button('Show the command')).toHaveAttribute('aria-expanded', 'false');
      await activate(copy);
      const error = form.getByRole('alert').filter({ hasText: 'Could not copy' });
      await expect(error).toBeVisible();
      await expect(button('Hide the command')).toHaveAttribute('aria-expanded', 'true');
      await expect(form.getByRole('group', { name: 'Command' })).toHaveText(COMMAND);
      await page.screenshot({ path: info.outputPath('copy-denied.png'), scale: 'css', animations: 'disabled' });
      await activate(copy);
      await expect(button('Copied')).toBeVisible();
      await expect(error).toHaveCount(0);
      expect(await page.evaluate(() => sessionStorage.getItem('synthetic-copy'))).toBe(COMMAND);
      await activate(button('Hide the command'));
      await activate(button('Paste'));
      const field = form.getByLabel('What Amazon Web Services shows');
      await expect(field).toBeFocused();
      await expect(field).toHaveAccessibleDescription('Paste in the field with the keyboard or a long press.');
      await expect(field).toHaveValue('');
      await expect(field).toHaveAttribute('type', 'password');
      await page.screenshot({ path: info.outputPath('manual-paste.png'), scale: 'css', animations: 'disabled' });
      expect(await form.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
      expect(writes()).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
