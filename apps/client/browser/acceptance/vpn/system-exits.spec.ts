import type { Locator, Page } from '@playwright/test';
import { ANDROID, IPHONE, expectPhoneFrame } from '../../gallery/code-phone/phone-frame';
import { onOperations } from '../../gallery/steps';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { expect, test } from '../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

// Only the synthetic shell sees these reads. Never forward an exit command, even an unexpected one.
function installExit({ origin, theme }: { origin: string; theme: string }) {
  localStorage.setItem('anima.theme', theme);
  localStorage.setItem('anima.vpn.last.' + origin + '.extension', 'on');
  Object.defineProperty(window, 'WebGL2RenderingContext', { value: undefined });
  const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
    invoke: (method: string, args?: { action?: string; request?: string }) => Promise<unknown>;
  };
  const fallback = shell.invoke;
  const actions: string[] = [];
  Reflect.set(window, 'exitActions', actions);
  let regions = 0;
  let checks = 0;
  function handleExit(input?: string) {
    if (input === 'status') {
      const stage = Number(sessionStorage.getItem('sample'));
      if (!stage) return { action: 'stop', value: '' };
      const traffic = { seconds: stage * 2, latency: 17, download: stage * 4096, upload: stage * 2048, address: '' };
      return { action: 'connect', value: 'Workshop', traffic };
    }
    actions.push('exit:' + String(input));
    if (input === 'diagnostics' && ++checks === 2) return { action: 'stop', value: 'Synthetic routes checked.' };
    throw new Error('Routing service unavailable');
  }

  function handleProvider(input?: string) {
    const request = JSON.parse(input ?? '{}') as { action: string; region?: string };
    actions.push('provider:' + request.action);
    if (request.action === 'regions' && ++regions === 2) return [{ city: 'Amsterdam', country: 'NL', id: 'ams' }];
    if (request.action === 'quotes' && request.region === 'ams') return [{ id: 'sample', monthly_cost: 7 }];
    throw new Error('Provider unavailable');
  }

  shell.invoke = async (name, args) => {
    if (name === 'link_status') return { joined: true, state: 'up', publicKey: 'fixture-local', path: 'direct' };
    if (name === 'link_exit') return handleExit(args?.action);
    if (name === 'cloud_hub_vpn') {
      actions.push('availability');
      return { version: 1, reason: 'inventory_unavailable' };
    }
    if (name === 'exit_cloud') return handleProvider(args?.request);
    if (name === 'cloud_vpn_operation' || name === 'link_join') {
      actions.push(name);
      throw new Error('Unexpected operation');
    }
    return fallback(name, args);
  };
}

async function open(page: Page, theme: string) {
  await installDesktopShell(page.context(), EVERY_STATE);
  await page.context().addInitScript(installExit, { origin: HUB_ORIGIN, theme });
  await onOperations(page, ['LinkDevices'], route => {
    const node = {
      name: 'Workshop', address: '192.0.2.20', key: 'fixture-peer', fingerprint: 'sample-workshop', path: 'DIRECT',
      streams: 0, relay: null, expiresAt: null, lastPresent: new Date().toISOString(), lastHandshake: null, sentBytes: null, receivedBytes: null,
    };
    return route.fulfill({ json: { data: { linkDevices: [node] } } });
  });
  await page.goto('/vpn');
  await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
  await page.evaluate(async () => { await document.fonts.ready; });
}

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
