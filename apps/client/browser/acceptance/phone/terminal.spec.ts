import type { Page } from '@playwright/test';
import { installSyntheticHub, type SyntheticHub } from '../../synthetic/synthetic-hub';
import { expect, test as base } from '../../test-hub';

const test = base.extend<{ hub: SyntheticHub & { sent: number[] } }>({
  hub: async ({ context }, use) => {
    const sent: number[] = [];
    const hub = await installSyntheticHub(context, { onTerminalInput: bytes => sent.push(...bytes) });
    await hub.signIn();
    const observed = { ...hub, sent };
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
