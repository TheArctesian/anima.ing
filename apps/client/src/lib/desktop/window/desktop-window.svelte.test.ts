// @vitest-environment jsdom
import { readFileSync } from 'node:fs';
import { URL } from 'node:url';
import { mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import TopBand from '$lib/code/shell/TopBand.svelte';

// Use the client's real platform detection. The native window manager is outside jsdom.
vi.mock('@tauri-apps/api/core', () => ({ isTauri: () => true }));

function read(file: string): unknown {
  const config = new URL('../../../../../desktop/src-tauri/' + file + '.json', import.meta.url);
  return JSON.parse(readFileSync(config, 'utf8'));
}

function mainWindow(file: string) {
  const { app } = read(file) as { app: { windows: Record<string, unknown>[] } };
  expect(app.windows).toHaveLength(1);
  expect(app.windows[0]).toMatchObject({
    label: 'main', title: 'Anima.ing', width: 1280, height: 800, dragDropEnabled: false,
  });
  return app.windows[0];
}

async function checkBand(agent: string, overlay: boolean) {
  const ua = vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue(agent);
  const app = mount(TopBand, { target: document.body, props: { clearsWindowControls: true, clearsWindowButtons: true } });
  try {
    const band = document.querySelector('[data-code-band]');
    expect(band?.getAttribute('data-tauri-drag-region')).toBe('deep');
    expect(band?.classList.contains('clears')).toBe(overlay);
    expect(band?.classList.contains('keeps')).toBe(!overlay);
    expect(read('capabilities/main')).toMatchObject({
      webviews: ['main'], permissions: expect.arrayContaining(['core:window:allow-start-dragging']),
    });
  } finally {
    ua.mockRestore();
    await unmount(app);
  }
}

function checkControls() {
  const controls = read('capabilities/window-controls');
  expect(controls).toMatchObject({
    webviews: ['main'], platforms: ['windows', 'linux'],
    permissions: ['core:window:allow-minimize', 'core:window:allow-toggle-maximize', 'core:window:allow-close'],
  });
  expect(controls).not.toHaveProperty('windows');
  expect(controls).not.toHaveProperty('remote');
}

it('NAV-007 keeps the desktop window geometry and leaves the Mac title buttons over the start of the band', async () => {
  expect(mainWindow('tauri.conf')).toMatchObject({ minWidth: 960, minHeight: 600, backgroundThrottling: 'disabled' });
  const mac = mainWindow('tauri.macos.conf');
  expect(mac).toMatchObject({
    minWidth: 960, minHeight: 600, titleBarStyle: 'Overlay', hiddenTitle: true, trafficLightPosition: { x: 16, y: 28 },
  });
  expect(mac?.decorations).not.toBe(false);
  await checkBand('Macintosh; Intel Mac OS X', true);
});

it('TC2 reserves the end of the frameless Windows band for the main window controls', async () => {
  expect(mainWindow('tauri.windows.conf')).toMatchObject({
    minWidth: 960, minHeight: 600, decorations: false, backgroundThrottling: 'disabled',
  });
  checkControls();
  await checkBand('Windows NT 10.0; Win64; x64', false);
});

it('TC2 keeps Linux frameless and scopes the linux-window-resize capability to its main webview', async () => {
  expect(mainWindow('tauri.linux.conf')).toMatchObject({ decorations: false, backgroundThrottling: 'disabled' });
  checkControls();
  const resize = read('capabilities/linux-window-resize');
  expect(resize).toMatchObject({
    webviews: ['main'], platforms: ['linux'], permissions: ['core:window:allow-start-resize-dragging'],
  });
  expect(resize).not.toHaveProperty('windows');
  expect(resize).not.toHaveProperty('remote');
  await checkBand('X11; Linux x86_64', false);
});
