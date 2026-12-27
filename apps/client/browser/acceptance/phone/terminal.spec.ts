import type { Page } from '@playwright/test';
import { installSyntheticHub, type SyntheticHub } from '../../synthetic/synthetic-hub';
import { expect, test as base } from '../../test-hub';

const test = base.extend<{ hub: SyntheticHub & { sent: number[]; disconnect: () => Promise<void> } }>({
  hub: async ({ context }, use) => {
    const sent: number[] = [];
    let disconnect!: () => Promise<void>;
    const hub = await installSyntheticHub(context, {
      onTerminalOpen: close => { disconnect = close; },
      onTerminalInput: bytes => sent.push(...bytes),
    });
    await hub.signIn();
    const observed = { ...hub, sent, disconnect: () => disconnect() };
    await use(observed);
  },
});

test.use({ reducedMotion: 'reduce', hasTouch: true });

async function openShell(page: Page) {
  let release!: () => void;
  const opening = new Promise<void>(resolve => { release = resolve; });
  await page.route('**/graphql', async route => {
    if (route.request().postData()?.includes('StartSession')) await opening;
    await route.fallback();
  });
  await page.goto('/devices');
  const connect = page.getByRole('button', { name: 'SSH to gpu-box' });
  await expect(connect).toBeVisible();
  if (page.viewportSize()?.width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
  await connect.tap();
  const bar = page.locator('.phone-session-bar');
  const keys = page.getByRole('toolbar', { name: 'Terminal keys' });
  try {
    await expect(bar.locator('b')).toHaveText('gpu-box');
    await expect(bar.locator('small')).toHaveText('SSH');
    await expect(keys.locator('button:disabled')).toHaveCount(12);
    for (const text of ['Request', 'Asking the hub for a session']) {
      const line = page.getByText(text, { exact: true });
      await expect(line).toBeInViewport({ ratio: 1 });
      // A font's descenders may extend beyond its line box. Check for ellipsis
      // across the row and make sure every wrapped line fits in its slot.
      const fits = await line.evaluate(el => {
        const slot = el.parentElement?.getBoundingClientRect();
        const box = el.getBoundingClientRect();
        return slot !== undefined && el.scrollWidth <= el.clientWidth && box.top >= slot.top && box.bottom <= slot.bottom;
      });
      expect(fits, text).toBe(true);
    }
    await page.screenshot({ path: test.info().outputPath('opening.png'), animations: 'disabled' });
  } finally {
    release();
  }
  await expect(bar.locator('small')).toHaveText(/^SSH\s\d\d:\d\d$/);
  await expect(keys.locator('button:enabled')).toHaveCount(12);
  await expect(keys.locator('.gap[aria-hidden="true"]')).toHaveCount(2);
  return { bar, keys };
}

for (const [width, height, theme] of [[320, 740, 'dark'], [390, 844, 'light'], [600, 390, 'dark']] as const) {
  test(`MOB-020 RA-050: SSH keyboard, modifiers and session bar at ${width}px`, async ({ page, watch, hub }) => {
    await page.setViewportSize({ width, height });
    await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
    const { bar, keys } = await openShell(page);
    if (height > 400) await page.setViewportSize({ width, height: height - 340 });
    for (const gap of await keys.locator('.gap').all()) await expect(gap).toBeVisible();
    await expect(bar.locator('button')).toHaveCount(3);
    const input = page.locator('.xterm-helper-textarea');
    await input.focus();
    const key = (name: string) => keys.getByRole('button', { name, exact: true });
    for (const name of ['Ctrl', 'Alt']) {
      await expect(key(name)).toHaveAttribute('aria-pressed', 'false');
      await key(name).tap();
      await expect(key(name)).toHaveAttribute('aria-pressed', 'true');
      await expect(input).toBeFocused();
    }
    await page.screenshot({ path: test.info().outputPath('active.png'), animations: 'disabled' });
    await page.keyboard.type('cx');
    for (const name of ['Ctrl', 'Alt']) await expect(key(name)).toHaveAttribute('aria-pressed', 'false');
    for (const name of ['Escape', 'Tab', 'Right', 'Hyphen']) await key(name).tap();
    await expect(input).toBeFocused();
    await expect.poll(() => hub.sent).toEqual([27, 3, 120, 27, 9, 27, 91, 67, 45]);
    await expect(key('Hyphen')).toBeInViewport({ ratio: 1 });
    for (const element of await bar.locator('button, b, small').all()) await expect(element).toBeInViewport({ ratio: 1 });
    await expect(keys).toBeInViewport({ ratio: 1 });
    await expect(bar.locator('small')).not.toHaveText('SSH 00:00');
    await bar.getByRole('button', { name: 'Hide keyboard' }).tap();
    await expect(input).not.toBeFocused();
    const screen = page.locator('.xterm-screen');
    await expect(screen).toBeInViewport({ ratio: 1 });
    const rowsHeight = await screen.evaluate(el => el.clientHeight);
    await page.setViewportSize({ width, height });
    if (height > 400) await expect.poll(() => screen.evaluate(el => el.clientHeight)).toBeGreaterThan(rowsHeight);
    await expect(screen).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: test.info().outputPath('terminal.png'), animations: 'disabled' });
    await bar.getByRole('button', { name: 'Back to devices' }).tap();
    await expect(page.locator('.phone-devices')).toBeVisible();
    expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(1);
    expect(watch.pageErrors).toEqual([]);
  });
}

for (const [modifier, code, theme] of [['Ctrl', [3], 'dark'], ['Alt', [27, 99], 'light']] as const) {
  test(`RA-050 RA-054: ${modifier} stays with the original shell on reconnect`, async ({ page, watch, hub }, info) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
    const { keys } = await openShell(page);
    const input = page.locator('.xterm-helper-textarea');
    const key = keys.getByRole('button', { name: modifier, exact: true });
    await input.focus();
    await key.tap();
    await expect(key).toHaveAttribute('aria-pressed', 'true');
    await page.evaluate(() => Object.defineProperty(navigator, 'onLine', { configurable: true, value: false }));
    await page.route('**/graphql', async route => {
      if (route.request().postData()?.includes('EndSession')) return route.abort('failed');
      await route.fallback();
    });
    await hub.disconnect();
    await expect(page.getByText('Connection to the hub lost.')).toBeVisible();
    await expect(key).toBeDisabled();
    await expect(input).not.toBeFocused();
    await expect(page.getByRole('button', { name: 'Hide keyboard' })).toBeDisabled();
    await expect(key).toHaveAttribute('aria-pressed', 'false');
    await page.screenshot({ path: info.outputPath('disconnected.png'), animations: 'disabled', scale: 'css' });
    await page.evaluate(() => {
      Reflect.deleteProperty(navigator, 'onLine');
      window.dispatchEvent(new Event('online'));
    });
    await expect(key).toBeEnabled();
    await expect(input).toBeFocused();
    await expect(key).toHaveAttribute('aria-pressed', 'false');
    await page.screenshot({ path: info.outputPath('reconnected.png'), animations: 'disabled', scale: 'css' });
    await page.keyboard.type('c');
    await expect.poll(() => hub.sent).toEqual([99]);
    await key.tap();
    await page.keyboard.type('cx');
    await expect.poll(() => hub.sent).toEqual([99, ...code, 120]);
    await expect(key).toHaveAttribute('aria-pressed', 'false');
    expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(2);
    expect(watch.pageErrors).toEqual([]);
  });
}

test('RA-050: manually reconnect a terminal after session end', async ({ page, hub }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  const { keys } = await openShell(page);
  const key = keys.getByRole('button', { name: 'Ctrl', exact: true });
  await key.tap();
  await hub.disconnect();
  const reconnect = page.getByRole('button', { name: 'Reconnect', exact: true });
  await expect(reconnect).toBeEnabled();
  await reconnect.tap();
  await expect(key).toBeEnabled();
  await expect(key).toHaveAttribute('aria-pressed', 'false');
});

for (const result of ['resolved', 'refused'] as const) {
  test(`RA-033 RA-054: ignore a late ${result} clipboard read from the previous SSH shell`, async ({ page, hub, watch }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.addInitScript(outcome => {
      let reads = 0;
      Object.defineProperty(navigator, 'clipboard', { value: {
        readText: () => {
          if (++reads > 1) return Promise.resolve('new');
          return new Promise<string>((resolve, reject) => {
            window.addEventListener('release-read', () => {
              if (outcome === 'refused') reject(new Error('Denied'));
              else resolve('old');
            }, { once: true });
            sessionStorage.setItem('waiting', 'yes');
          });
        },
      } });
    }, result);
    await page.route('**/graphql', async route => {
      if (!route.request().postData()?.includes('DeviceTransfer')) return route.fallback();
      await route.fulfill({ json: { data: { device: { transfer: { copy: false, paste: true } } } } });
    });
    const { bar } = await openShell(page);
    const input = page.locator('.xterm-helper-textarea');
    const menu = bar.getByRole('button', { name: 'Session menu' });
    const paste = page.getByRole('menuitem', { name: /^Paste/ });
    await menu.tap();
    await paste.tap();
    expect(await page.evaluate(() => sessionStorage.getItem('waiting'))).toBe('yes');
    await hub.disconnect();
    await page.getByRole('button', { name: 'Reconnect', exact: true }).tap();
    await expect(input).toBeFocused();
    await bar.getByRole('button', { name: 'Hide keyboard' }).tap();
    await expect(input).not.toBeFocused();
    await page.evaluate(() => window.dispatchEvent(new Event('release-read')));
    await expect.soft(input).not.toBeFocused({ timeout: 1000 });
    await expect(page.getByText(/Could not read your clipboard/)).toHaveCount(0);
    await menu.tap();
    await paste.tap();
    await expect(input).toBeFocused();
    await expect.poll(() => hub.sent).toEqual(Array.from(new TextEncoder().encode('new')));
    expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(2);
    expect(watch.pageErrors).toEqual([]);
  });
}
