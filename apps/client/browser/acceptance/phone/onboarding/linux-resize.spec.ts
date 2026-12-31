import type { Page } from '@playwright/test';
import { standInShell } from '../../../design/shell';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { expect, test } from '../../../test-hub';

const width = 1024;
const height = 720;
test.use({
  reducedMotion: 'reduce', viewport: { width, height },
  userAgent: 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15',
});

type Mode = 'normal' | 'maximised' | 'fullscreen' | 'unavailable';

// Exercise the actual Tauri JS bridge and its resize subscriptions without touching a host window.
function installFrame(theme: string) {
  localStorage.setItem('anima.theme', theme);
  type Callback = (event: unknown) => void;
  const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
    invoke: (name: string, args?: Record<string, unknown>) => Promise<unknown>;
    transformCallback: (handler: Callback, once?: boolean) => number;
  };
  const { invoke, transformCallback } = shell;
  const handlers = new Map<number, Callback>();
  const listeners = new Set<number>();
  const drags: unknown[] = [];
  let mode: Mode = 'normal';
  const resize = (next: Mode) => {
    mode = next;
    for (const id of listeners) {
      handlers.get(id)?.({ event: 'tauri://resize', id, payload: { width: innerWidth, height: innerHeight } });
    }
  };
  Reflect.set(window, 'linuxFrame', { resize, drags });
  shell.transformCallback = (handler, once) => {
    const id = transformCallback(handler, once);
    handlers.set(id, handler);
    return id;
  };
  shell.invoke = async (command, args = {}) => {
    if (args['event'] === 'tauri://resize') {
      if (command === 'plugin:event|listen') listeners.add(Number(args['handler']));
      if (command === 'plugin:event|unlisten') listeners.delete(Number(args['eventId']));
    }
    switch (command) {
      case 'plugin:window|is_fullscreen':
        if (mode === 'unavailable') throw new Error('Window state unavailable');
        return mode === 'fullscreen';
      case 'plugin:window|is_maximized': return mode === 'maximised';
      case 'plugin:window|toggle_maximize': return resize(mode === 'maximised' ? 'normal' : 'maximised');
      case 'plugin:window|start_resize_dragging':
        drags.push(args['value']);
        return null;
      default: return invoke(command, args);
    }
  };
}

async function checkEdges(page: Page, direction: 'ltr' | 'rtl') {
  await page.evaluate(dir => { document.documentElement.dir = dir; }, direction);
  const edges = [
    ['North', width / 2, 1, 'ns'], ['NorthEast', width - 6, 6, 'nesw'],
    ['East', width - 2, height / 2, 'ew'], ['SouthEast', width - 6, height - 6, 'nwse'],
    ['South', width / 2, height - 2, 'ns'], ['SouthWest', 6, height - 6, 'nesw'],
    ['West', 1, height / 2, 'ew'], ['NorthWest', 6, 6, 'nwse'],
  ] as const;
  for (const [name, x, y, cursor] of edges) {
    const hit = await page.evaluate(({ x, y }) => {
      const target = document.elementFromPoint(x, y);
      return target && [target.getAttribute('data-direction'), getComputedStyle(target).cursor];
    }, { x, y });
    expect(hit, direction + ' ' + name).toEqual([name, cursor + '-resize']);
    await page.mouse.click(x, y);
  }
  await page.mouse.click(1, height / 2, { button: 'right' });
  const drags = await page.evaluate(() => {
    const frame = Reflect.get(window, 'linuxFrame') as { drags: string[] };
    return frame.drags.splice(0);
  });
  expect(drags).toEqual(edges.map(([name]) => name));
}

async function captureControls(page: Page, name: string) {
  const controls = page.getByRole('group', { name: 'Window', exact: true });
  await expect(controls.getByRole('button')).toHaveCount(3);
  for (const button of await controls.getByRole('button').all()) {
    await expect(button).toBeInViewport({ ratio: 1 });
    await button.click({ trial: true });
  }
  await page.mouse.move(width / 2, height / 2);
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function exerciseFrame(page: Page, browserName: string, theme: 'light' | 'dark') {
  const facts = JSON.stringify({ origin: HUB_ORIGIN, port: 1234, linkKey: 'synthetic' });
  await page.addInitScript(`(${standInShell.toString()})(${facts}); (${installFrame.toString()})(${JSON.stringify(theme)});`);
  await page.goto('/sign-in');
  const handles = page.locator('.handles > [data-direction]');
  await expect(page.locator('html')).toHaveAttribute('data-titlebar', 'frameless');
  await expect(handles).toHaveCount(8);
  await checkEdges(page, 'rtl');
  await checkEdges(page, 'ltr');

  const maximise = page.getByRole('button', { name: 'Maximise window' });
  await page.getByRole('button', { name: 'Minimise window' }).focus();
  await page.keyboard.press(browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
  await expect(maximise).toBeFocused();
  await expect(maximise).toHaveCSS('outline-style', 'solid');
  await captureControls(page, 'resize-ready');
  await page.keyboard.press('Enter');
  const restore = page.getByRole('button', { name: 'Restore window' });
  await expect(restore).toBeFocused();
  await expect(handles).toHaveCount(0);
  await captureControls(page, 'maximised');
  await restore.click();
  await expect(maximise).toBeVisible();
  await expect(handles).toHaveCount(8);

  for (const mode of ['fullscreen', 'normal', 'unavailable', 'normal'] as const) {
    await page.evaluate(next => {
      const frame = Reflect.get(window, 'linuxFrame') as { resize: (value: Mode) => void };
      frame.resize(next);
    }, mode);
    await expect(handles).toHaveCount(mode === 'normal' ? 8 : 0);
  }
  await checkEdges(page, 'ltr');
  await captureControls(page, 'restored');
}

test('TC2: Linux sign-in resize edges follow window state in light mode', async ({ page, browserName, watch }) => {
  await exerciseFrame(page, browserName, 'light');
  expect(watch.pageErrors).toEqual([]);
});

test('TC2: Linux sign-in resize edges follow window state in dark mode', async ({ page, browserName, watch }) => {
  await exerciseFrame(page, browserName, 'dark');
  expect(watch.pageErrors).toEqual([]);
});
