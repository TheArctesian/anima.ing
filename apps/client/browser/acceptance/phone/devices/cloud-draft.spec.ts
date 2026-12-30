import type { Locator, Page } from '@playwright/test';
import { ANDROID, IPHONE, expectPhoneFrame } from '../../../gallery/code-phone/phone-frame';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

const account = {
  id: 'a1', label: 'Studio', provider: { key: 'hetzner', name: 'Hetzner Cloud', sizedByHand: false },
  state: 'CONNECTED', fault: null, currency: 'EUR', monthlyLimit: 40, mostServers: null, monthlyCost: 0, unpricedServers: 0,
};
const options = {
  currency: 'EUR', locations: [{ id: 'fsn1', name: 'Falkenstein' }, { id: 'ash', name: 'Ashburn' }],
  types: [{ id: 'cx23', name: 'CX23', cores: 2, memoryMb: 4096, diskGb: 40, prices: [{ location: 'fsn1', hourly: null, monthly: 4 }] }],
  images: [{ id: 'ubuntu', name: 'Ubuntu 24.04', location: null }], sshKeys: [],
};
const server = { id: '7', name: 'Shop front', suggestedName: 'shop-front', location: 'fsn1', type: 'cx23', state: 'RUNNING', device: null };
const install = {
  line: 'Synthetic installation preview for an isolated test server at shop-front.example.invalid',
  code: 'SAMPLE-ONLY-0000', expiresAt: '2030-01-01T12:00:00Z',
};

async function syntheticCloud(page: Page) {
  const imports: unknown[] = [];
  const reads = {
    CloudAccounts: { cloudAccounts: [account] }, CloudServers: { cloudServers: [] },
    CloudAccountOptions: { cloudAccountOptions: options }, CloudFoundServers: { cloudFoundServers: [server] },
  };
  for (const [operation, data] of Object.entries(reads)) {
    await onOperations(page, [operation], route => route.fulfill({ json: { data } }));
  }
  await onOperations(page, ['ImportCloudServer'], async route => {
    const { variables } = route.request().postDataJSON() as { variables: unknown };
    imports.push(variables);
    await route.fulfill({ json: { data: { importCloudServer: { install } } } });
  });
  return imports;
}

function button(dialog: Locator, name: string) {
  return dialog.getByRole('button', { name, exact: true });
}

async function reveal(target: Locator) {
  await expect(target).toBeVisible();
  await target.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect.poll(() => target.evaluate(node => {
    const box = node.getBoundingClientRect();
    return box.left >= 0 && box.right <= innerWidth && [0.15, 0.85].every(y =>
      node.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height * y)));
  })).toBe(true);
}

async function capture(dialog: Locator, name: string) {
  await expect(dialog).toHaveCSS('opacity', '1');
  await expect(dialog.locator('.glass-layer')).toHaveAttribute('data-solid');
  await dialog.page().screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
  expect.soft(await dialog.locator('.body').first().evaluate(node => node.scrollWidth - node.clientWidth)).toBeLessThanOrEqual(1);
}

async function checkSize(dialog: Locator) {
  const size = dialog.getByLabel('Size', { exact: true });
  await expect(size).toHaveValue('cx23');
  const selected = dialog.locator('.selected').filter({ hasText: 'CX23: 2 CPU, 4 GB memory, 40 GB disk' });
  await expect(selected).toBeVisible();
  await reveal(size);
  await expect(selected).toBeInViewport({ ratio: 1 });
  expect(await selected.evaluate(node => {
    const box = node.getBoundingClientRect();
    const range = document.createRange();
    range.selectNodeContents(node);
    const text = range.getBoundingClientRect();
    const arrow = node.parentElement?.querySelector('.chevron')?.getBoundingClientRect();
    return arrow && text.right <= arrow.left && text.left >= box.left && text.top >= box.top && text.bottom <= box.bottom;
  })).toBe(true);
  await capture(dialog, 'capacity');
}

async function checkOrder(dialog: Locator) {
  await button(dialog, 'New server').tap();
  const make = button(dialog, 'Make server');
  const name = dialog.getByRole('textbox', { name: 'Name', exact: true });
  const location = dialog.getByLabel('Location', { exact: true });
  const ending = dialog.getByLabel('Delete it automatically');
  await expect(make).toBeDisabled();
  await name.fill('shop-front');
  await expect(make).toBeEnabled();
  await expect(ending).toHaveValue('keep');
  await location.selectOption('ash');
  await expect(make).toBeDisabled();
  await expect(dialog.getByLabel('Size', { exact: true })).toHaveCount(0);
  await reveal(dialog.getByText('Nothing is for sale in this location now.'));
  await capture(dialog, 'unavailable');
  await location.selectOption('fsn1');
  await expect(make).toBeEnabled();
  await expect(name).toHaveValue('shop-front');
  await expect(dialog.getByText('EUR 4.00 a month')).toBeVisible();
  await checkSize(dialog);
  await ending.selectOption('idle-1');
  const warning = dialog.getByText(/Anima deletes the server and its disk without asking again/);
  await expect(warning).toContainText('A server that only waits for visitors is idle too.');
  await reveal(warning);
  await capture(dialog, 'idle-warning');
  await ending.selectOption('keep');
  await expect(warning).toHaveCount(0);
  await button(dialog, 'Back').tap();
}

async function checkImport(dialog: Locator, imports: unknown[]) {
  await button(dialog, 'Import server').tap();
  await expect(dialog.getByText('cx23, fsn1, running')).toBeVisible();
  await button(dialog, 'Import Shop front').tap();
  const name = dialog.getByRole('textbox', { name: 'Name in Anima' });
  await expect(name).toHaveValue('shop-front');
  await name.fill('Shop front');
  await button(dialog, 'Import server').tap();
  const reason = 'Use 1 to 63 small letters, digits and hyphens.';
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  await expect(name).toHaveAccessibleDescription(reason);
  await reveal(dialog.getByRole('alert').filter({ hasText: reason }));
  await capture(dialog, 'invalid-name');
  expect(imports).toEqual([]);
  await name.fill('shop-test');
  await button(dialog, 'Import server').tap();
  await expect(dialog.getByText(/Sign in to Shop front/)).toContainText('The code works once');
  expect(imports).toEqual([{ input: { account: account.id, server: server.id, name: 'shop-test' } }]);
}

async function checkPreview(dialog: Locator) {
  const code = dialog.getByRole('group', { name: 'Install code' }).locator('code');
  const command = dialog.getByRole('group', { name: 'Command' }).locator('code');
  const mask = '••••••••••••';
  await expect(code).toHaveText(mask);
  await expect(command).toHaveText(install.line.slice(0, 64) + '…');
  await button(dialog, 'Show whole command').tap();
  await expect(command).toHaveText(install.line);
  await expect(code).toHaveText(mask);
  await reveal(command);
  await capture(dialog, 'masked');
  const show = button(dialog, 'Show code');
  expect(await show.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
  await show.tap();
  await expect(code).toHaveText(install.code);
  await expect(button(dialog, 'Hide code')).toHaveAttribute('aria-expanded', 'true');
  await reveal(code);
  await capture(dialog, 'synthetic-preview');
  await button(dialog, 'Hide code').tap();
  await expect(code).toHaveText(mask);
  await expect(dialog.getByText(install.code)).toHaveCount(0);
  await button(dialog, 'Done').tap();
  await expect(button(dialog, 'New server')).toBeVisible();
  await expect(code).toHaveCount(0);
}

async function closeDraftByTouch(dialog: Locator, add: Locator) {
  const page = dialog.page();
  const choice = page.getByRole('dialog', { name: 'Add device' });
  await add.tap();
  await button(choice, 'Server in your own cloud').tap();
  await button(dialog, 'New server').tap();
  const name = dialog.getByRole('textbox', { name: 'Name', exact: true });
  await name.fill('discard-me');
  await expect(button(dialog, 'Make server')).toBeEnabled();
  const close = button(dialog, 'Close');
  await expect(close).toBeInViewport({ ratio: 1 });
  await expect.poll(() => close.evaluate(node => {
    const box = node.getBoundingClientRect();
    return Math.min(box.width, box.height) >= 44 && [0.1, 0.9].every(x => [0.1, 0.9].every(y =>
      node.contains(document.elementFromPoint(box.x + box.width * x, box.y + box.height * y))));
  })).toBe(true);
  await capture(dialog, 'close-draft');
  // Tap inside the enlarged button but outside its former 32px target.
  await close.tap({ position: { x: 3, y: 22 } });
  await expect(dialog).toBeHidden();
  await expect(choice).toBeHidden();
  await expect(add).toBeInViewport({ ratio: 1 });
  await add.tap();
  await button(choice, 'Server in your own cloud').tap();
  await button(dialog, 'New server').tap();
  await expect(name).toHaveValue('');
  await expect(button(dialog, 'Make server')).toBeDisabled();
  await button(dialog, 'Close').tap();
  await expect(dialog).toBeHidden();
}

for (const [width, height, theme, userAgent] of [[320, 740, 'dark', ANDROID], [390, 844, 'light', IPHONE]] as const) {
  test.describe('Phone cloud drafts at ' + String(width) + 'px', () => {
    test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent, viewport: { width, height } });

    test('review an unavailable location, discard the order and preview a synthetic import', async ({ page, hub, watch }) => {
      const imports = await syntheticCloud(page);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/devices');
      const add = page.getByRole('button', { name: 'Add device', exact: true });
      await expect(add).toBeVisible();
      await expectPhoneFrame(page);
      await page.evaluate(() => document.fonts.ready);
      await add.tap();
      await button(page.getByRole('dialog', { name: 'Add device' }), 'Server in your own cloud').tap();
      const dialog = page.getByRole('dialog', { name: 'Your cloud servers' });
      await checkOrder(dialog);
      await checkImport(dialog, imports);
      await checkPreview(dialog);
      await page.keyboard.press('Escape');
      await expect(dialog).toBeHidden();
      await closeDraftByTouch(dialog, add);
      for (const operation of ['CreateCloudServer', 'DeleteCloudServer', 'ConnectCloudAccount', 'SetCloudServerEnd', 'ImportCloudServer']) {
        expect(hub.recording.where({ operation })).toHaveLength(0);
      }
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
