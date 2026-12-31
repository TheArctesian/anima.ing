import type { Locator, Page } from '@playwright/test';
import { ANDROID, IPHONE, expectPhoneFrame } from '../../gallery/code-phone/phone-frame';
import { open } from './exit-shell';
import { HUB_ORIGIN } from '../../synthetic/access';
import { expect, test } from '../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

async function frame(target: Locator, name: string) {
  await expect(target).toBeVisible();
  await target.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect.poll(() => target.evaluate(node => {
    const box = node.getBoundingClientRect();
    return node.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2));
  })).toBe(true);
  await target.page().screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function actions(page: Page) {
  return page.evaluate(() => Reflect.get(window, 'exitActions') as string[]);
}

function button(panel: Locator, name: string) {
  return panel.getByRole('button', { name, exact: true });
}

async function profile(panel: Locator) {
  await expect(panel.getByRole('button', { name: /Workshop.*Connect/ })).toBeEnabled();
  await expect(panel.getByText(/3D map unavailable/)).toBeVisible();
  await button(panel, 'Hide map').press('Enter');
  await expect(button(panel, 'Show map')).toHaveAttribute('aria-pressed', 'false');
  await button(panel, 'Profiles').press('Enter');
  const quick = panel.getByLabel('Quick Connect preference');
  const city = panel.getByLabel('City for Workshop');
  await quick.selectOption('sample-workshop');
  await panel.getByLabel('Node type for Workshop').selectOption('Local server');
  await city.selectOption('ams');
  const trust = panel.getByRole('checkbox', { name: 'Trust Workshop as a backup' });
  await trust.press('Space');
  await expect(trust).toBeChecked();
  await frame(city, 'profile');
  await button(panel, 'Nodes').press('Enter');
  const search = panel.getByPlaceholder('Search nodes');
  await search.fill('Paris');
  await expect(panel.getByText('No matching nodes.')).toBeVisible();
  await search.fill('Amsterdam');
  await expect(panel.getByRole('button', { name: /Workshop.*Amsterdam/ })).toBeVisible();
  await button(panel, 'Profiles').press('Enter');
  await expect(quick).toHaveValue('sample-workshop');
  await expect(city).toHaveValue('ams');
  await expect(trust).toBeChecked();
}

async function diagnostics(panel: Locator) {
  const tab = test.info().project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
  await button(panel, 'Profiles').press(tab);
  await expect(button(panel, 'Orders')).toBeFocused();
  await panel.page().keyboard.press(tab);
  await expect(button(panel, 'Settings')).toBeFocused();
  await panel.page().keyboard.press('Enter');
  await expect(panel.getByRole('checkbox', { name: /^Kill switch/ })).toBeChecked();
  const trusted = panel.getByLabel('Trusted Wi-Fi names');
  await trusted.fill('Fixture desk');
  const check = button(panel, 'Check routing');
  await check.press('Enter');
  const failure = panel.getByText('Could not reach the routing service.');
  await frame(failure, 'diagnostics-failed');
  await check.press('Enter');
  await expect(failure).toHaveCount(0);
  await expect(panel.getByText('Synthetic routes checked.')).toBeVisible();
  await button(panel, 'Nodes').press('Enter');
  await button(panel, 'Settings').press('Enter');
  await expect(trusted).toHaveValue('Fixture desk');
}

async function traffic(panel: Locator) {
  const page = panel.page();
  await page.evaluate(() => sessionStorage.setItem('sample', '1'));
  await expect(panel.getByText('Disconnect to change routing settings.')).toBeVisible();
  await expect(panel.getByLabel('Trusted Wi-Fi names')).toBeDisabled();
  await expect(panel.getByRole('checkbox', { name: /^Kill switch/ })).toBeDisabled();
  const chart = panel.getByRole('img', { name: 'Recent download and upload rates' });
  const meter = panel.locator('.meter');
  await expect(meter).toContainText('4.0 KiB received');
  await page.evaluate(() => sessionStorage.setItem('sample', '2'));
  await expect(meter).toContainText('8.0 KiB received');
  await expect(meter).toContainText('4.0 KiB sent');
  await expect(meter).toContainText('2.0 KiB/s');
  await expect(meter).toContainText('1.0 KiB/s');
  await expect(meter).toContainText('00:00:04');
  await frame(chart, 'traffic');
  await button(panel, 'Profiles').press('Enter');
  const measure = button(panel, 'Measure and select fastest');
  await expect(measure).toBeDisabled();
  await frame(measure, 'locked-measure');
  await page.evaluate(() => sessionStorage.removeItem('sample'));
  await expect(chart).toHaveCount(0);
  await expect(measure).toBeEnabled();
  await frame(panel.getByText('Connection lost. Normal system routing has resumed.'), 'lost');
}

async function quotes(panel: Locator) {
  await button(panel, 'Orders').press('Enter');
  await expect(panel.getByText('Inventory unavailable. Try refreshing.')).toBeVisible();
  await button(panel, 'Manage direct orders').press('Enter');
  await expect(button(panel, 'Check order')).toBeDisabled();
  await expect(panel.getByLabel('Provider API key')).toHaveValue('');
  await button(panel, 'Browse direct rentals').press('Enter');
  await expect(panel.getByText('Could not load locations.')).toBeVisible();
  await frame(button(panel, 'Retry'), 'regions-failed');
  await button(panel, 'Retry').press('Enter');
  await panel.getByRole('button', { name: /Amsterdam, Netherlands/ }).press('Enter');
  await panel.getByLabel('Compute plan').selectOption('sample');
  await panel.getByLabel('Order name').fill('sample-order');
  const cap = panel.getByLabel('Monthly plan limit');
  await cap.fill('6');
  const warning = panel.getByRole('alert').filter({ hasText: 'Plan exceeds your monthly limit.' });
  const rent = button(panel, 'Rent and connect');
  await expect(rent).toBeDisabled();
  await frame(warning, 'plan-over-limit');
  await cap.fill('7');
  await expect(warning).toHaveCount(0);
  await expect(panel.getByRole('checkbox', { name: /I accept my provider/ })).not.toBeChecked();
  await expect(panel.getByLabel('Provider API key')).toHaveValue('');
  await expect(rent).toBeDisabled();
  await frame(rent, 'order-blocked');
  await button(panel, 'Back to orders').press('Enter');
  await expect(rent).toHaveCount(0);
  await expect(button(panel, 'Manage direct orders')).toBeVisible();
}

async function addressRecovery(page: Page, theme: string) {
  await page.addInitScript(origin => {
    const key = 'anima.vpn.last.' + origin + '.profiles';
    if (!localStorage.getItem(key)) localStorage.setItem(key, JSON.stringify({ quick: 'offline-peer' }));
  }, HUB_ORIGIN);
  await open(page, theme);
  const panel = page.locator('.vpn-browser');
  await button(panel, 'Profiles').press('Enter');
  const quick = panel.getByLabel('Quick Connect preference');
  await expect(quick.locator('option[value="sample-workshop"]')).toHaveCount(1);
  await expect(quick.locator('option:checked')).toHaveText('Saved node offline');
  await frame(quick, 'offline-node');
  await quick.selectOption('sample-workshop');
  await expect(quick.getByText('Saved node offline')).toHaveCount(0);
  await button(panel, 'Settings').press('Enter');
  const lookup = panel.getByRole('checkbox', { name: /^Show public IP/ });
  await expect(lookup).not.toBeChecked();
  await lookup.press('Space');
  await expect(lookup).toBeChecked();
  expect(await actions(page)).toEqual([]);
  await page.reload();
  await expect(panel.getByRole('button', { name: /Workshop.*Connect/ })).toBeEnabled();
  await button(panel, 'Profiles').press('Enter');
  await expect(quick).toHaveValue('sample-workshop');
  await button(panel, 'Settings').press('Enter');
  await expect(lookup).toBeChecked();
  const meter = panel.locator('.meter');
  await page.evaluate(() => sessionStorage.setItem('sample', '1'));
  await expect(meter).toContainText('Exit IP · Checking…');
  await expect(lookup).toBeDisabled();
  await page.evaluate(() => sessionStorage.setItem('sample', '6'));
  await frame(meter.getByText('Exit IP · Unavailable'), 'address-unavailable');
  await page.evaluate(() => sessionStorage.setItem('sample', '7'));
  await frame(meter.getByText('Exit IP · 192.0.2.42'), 'address-recovered');
  await page.evaluate(() => sessionStorage.removeItem('sample'));
  await expect(meter).toHaveCount(0);
  await expect(lookup).toBeEnabled();
  await lookup.press('Space');
  await expect(lookup).not.toBeChecked();
  await page.evaluate(() => sessionStorage.setItem('sample', '7'));
  await expect(meter).toContainText('Connected time');
  await expect(meter).not.toContainText('192.0.2.42');
  expect(await actions(page)).toEqual([]);
}

async function dismissPending(page: Page, theme: string) {
  await page.addInitScript(origin => {
    const row = { start: Date.now(), monthly: 7, expiry: 0, onDisconnect: false };
    localStorage.setItem('anima.vpn.last.' + origin + '.rentals', JSON.stringify([
      { ...row, id: 'pending:one', name: 'first-order', label: 'one' },
      { ...row, id: 'existing', name: 'second-order', label: 'two', failed: true },
    ]));
  }, HUB_ORIGIN);
  await open(page, theme);
  const panel = page.locator('.vpn-browser');
  await button(panel, 'Orders').press('Enter');
  await button(panel, 'Manage direct orders').press('Enter');
  const pending = panel.getByRole('button', { name: /first-order/ });
  const failed = panel.getByRole('button', { name: /second-order.*cleanup failed/ });
  const reminder = panel.getByText(/Unconfirmed purchase/);
  await expect(pending).toBeVisible();
  await frame(reminder, 'unconfirmed-purchase');
  await button(panel, 'Dismiss unconfirmed order').press('Enter');
  await expect(reminder).toHaveCount(0);
  await expect(pending).toHaveCount(0);
  await button(panel, 'Back to orders').press('Enter');
  await button(panel, 'Manage direct orders').press('Enter');
  await expect(pending).toHaveCount(0);
  await failed.press('Enter');
  await expect(panel.getByLabel('Order name')).toHaveValue('second-order');
  await expect(button(panel, 'Check order')).toBeDisabled();
  await frame(failed, 'cleanup-failed');
  expect(await actions(page)).toEqual(['availability', 'availability']);
}

test.afterEach(async ({ hub, watch }) => {
  for (const operation of ['OpenInternetExit', 'CreateLinkInvite', 'RevokeLinkDevice']) {
    expect(hub.recording.where({ operation })).toHaveLength(0);
  }
  expect(hub.recording.foreignRequests).toBe(0);
  expect(watch.pageErrors).toEqual([]);
});

for (const [width, theme] of [[1280, 'dark'], [1024, 'light']] as const) {
  test.describe('Desktop System VPN at ' + String(width) + 'px ' + theme, () => {
    test.use({ viewport: { width, height: 900 }, userAgent: 'Mozilla/5.0 (X11; Linux x86_64)' });
    test('LINK-EXIT: retain node preferences, recover diagnostics and lock routing during traffic', async ({ page }) => {
      await open(page, theme);
      const panel = page.locator('.vpn-browser');
      await profile(panel);
      await diagnostics(panel);
      await traffic(panel);
      expect(await actions(page)).toEqual(['exit:diagnostics', 'exit:diagnostics']);
    });
    test('LINK-EXIT: replace an offline preference and follow the public address through lookup recovery', async ({ page }) => {
      await addressRecovery(page, theme);
    });
    test('LINK-EXIT-CLOUD: dismiss only the unconfirmed reminder and retain the failed cleanup record', async ({ page }) => {
      await dismissPending(page, theme);
    });
    test('LINK-EXIT-CLOUD: retry region lookup and leave a capped quote without ordering', async ({ page }) => {
      await open(page, theme);
      await quotes(page.locator('.vpn-browser'));
      expect(await actions(page)).toEqual(['availability', 'provider:regions', 'provider:regions', 'provider:quotes', 'availability']);
    });
  });
}

for (const [width, userAgent, theme] of [[320, ANDROID, 'dark'], [390, IPHONE, 'light']] as const) {
  test.describe('Mobile System VPN at ' + String(width) + 'px ' + theme, () => {
    test.use({ userAgent, hasTouch: true, viewport: { width, height: 844 } });
    test('LINK-EXIT: direct phone link explains desktop availability and returns to Extensions', async ({ page }) => {
      await open(page, theme);
      const message = page.getByText(/System VPN is available in the desktop app/);
      const link = message.getByRole('link', { name: 'Extensions' });
      await expectPhoneFrame(page);
      await expect(page.getByRole('button', { name: 'Quick Connect' })).toHaveCount(0);
      await expect(link).toHaveAttribute('href', '/extensions');
      await frame(link, 'desktop-only');
      await link.tap();
      await expect(page).toHaveURL(/\/extensions$/);
      await expectPhoneFrame(page);
      expect(await actions(page)).toEqual([]);
    });
  });
}
