import type { Locator } from '@playwright/test';
import { BEARER_TOKEN, HUB_ORIGIN } from '../../../synthetic/access';
import { expect, test } from '../../../test-hub';

test.use({
  userAgent: 'Mozilla/5.0 (Linux; Android 15; Pixel 8; wv) AppleWebKit/537.36 Chrome/124.0 Mobile Safari/537.36',
  hasTouch: true,
  reducedMotion: 'reduce',
});

function androidReport({ origin, token, theme }: { origin: string; token: string; theme: string }) {
  localStorage.setItem('anima.hubAddress', origin);
  localStorage.setItem('anima.theme', theme);
  Reflect.set(window, 'isTauri', true);
  Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined });
  const commands: string[] = [];
  Reflect.set(window, 'workloadCommands', commands);
  let reads = 0;
  Reflect.set(window, '__TAURI_INTERNALS__', {
    metadata: { currentWindow: { label: 'main' }, currentWebview: { windowLabel: 'main' } },
    transformCallback: () => 1,
    unregisterCallback: () => undefined,
    invoke: async (name: string, args: { origin: string; action: string }) => {
      if (name === 'access_token_read') return token;
      if (name === 'link_status') return { joined: false };
      if (name === 'android_workload') {
        if (args.action !== 'status' || args.origin !== origin) commands.push(args.action);
        return { state: 'stopped', name: '', completed: 0, linuxAvailable: false };
      }
      if (name !== 'runner_capabilities_read') return null;
      const first = ++reads === 1;
      return {
        schemaVersion: 1, platform: 'android', simulated: true, osVersion: '15',
        observedAt: first ? '2026-04-02T10:45:00Z' : '2026-04-02T10:46:00Z',
        charging: 'charging', thermal: first ? 'moderate' : 'light',
        lowPowerMode: false, foreground: true, logicalCPUCount: 8, activeCPUCount: first ? 4 : 8,
        physicalMemoryBytes: 4 * 1024 ** 3, availableStorageBytes: 768 * 1024 ** 2,
        ...(first ? {} : { availableSystemMemoryBytes: 512 * 1024 ** 2 }),
      };
    },
  });
}

async function reach(control: Locator) {
  await control.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect.poll(() => control.evaluate(node => {
    const box = node.getBoundingClientRect();
    const nav = document.querySelector('#main-nav')?.getBoundingClientRect();
    return !!nav && box.left >= 0 && box.right <= innerWidth && box.top >= 0 && box.bottom <= nav.top
      && box.height >= 44 && box.width >= 44 && node.contains(document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2));
  })).toBe(true);
}

async function expectReportEnd(details: Locator) {
  await expect.poll(() => details.evaluate(node => {
    const content = node.firstChild;
    const nav = document.querySelector('#main-nav')?.getBoundingClientRect();
    if (!(content instanceof Text) || !nav) return false;
    const start = content.data.lastIndexOf('"availableSystemMemoryBytes"');
    if (start < 0 || !content.data.trimEnd().endsWith('}')) return false;
    const range = document.createRange();
    range.setStart(content, start);
    range.setEnd(content, content.data.trimEnd().length);
    const lines = [...range.getClientRects()].filter(rect => rect.width > 0);
    return lines.length >= 2 && lines.every(rect =>
      rect.top >= 0 && rect.bottom <= nav.top && rect.left >= 0 && rect.right <= innerWidth
      && node.contains(document.elementFromPoint(rect.x + rect.width / 2, rect.y + rect.height / 2)));
  })).toBe(true);
}

for (const [width, height, theme] of [[320, 568, 'dark'], [390, 844, 'light']] as const) {
  test(`DS-14: Android system memory recovers in the phone capability report at ${width}px`, async ({ page, hub, watch }, info) => {
    await page.setViewportSize({ width, height });
    await page.addInitScript(androidReport, { origin: HUB_ORIGIN, token: BEARER_TOKEN, theme });
    await page.goto('/settings#settings-runner');
    const panel = page.locator('section[aria-labelledby="settings-runner"]');
    const read = panel.getByRole('button', { name: 'Read capabilities' });
    const refresh = panel.getByRole('button', { name: 'Refresh', exact: true });
    const memory = panel.locator('.row').filter({ hasText: 'Available system memory' });
    const summary = panel.getByText('Technical report', { exact: true });
    const details = panel.locator('pre');
    const capture = (file: string) => page.screenshot({ path: info.outputPath(file), animations: 'disabled', scale: 'css' });
    await expect(panel.getByText('Stopped', { exact: true })).toBeVisible();
    await page.evaluate(() => document.fonts.ready);
    await reach(read);
    await read.tap();
    await expect(panel.getByText('Android 15 · 4 active CPU cores')).toBeVisible();
    await expect(panel.getByText('Available app memory')).toHaveCount(0);
    await expect(memory).toContainText('Unavailable');
    await reach(memory);
    await capture('missing-memory.png');
    await reach(summary);
    await summary.tap();
    await expect(details).toContainText('"platform": "android"');
    await expect(details).not.toContainText('availableSystemMemoryBytes');
    await reach(refresh);
    await refresh.tap();
    await expect(panel.getByText('Android 15 · 8 active CPU cores')).toBeVisible();
    await expect(memory).toContainText('512 MiB');
    await expect(panel.getByText('768 MiB')).toBeVisible();
    await expect(details).toContainText('"availableSystemMemoryBytes": 536870912');
    await expect(details).toContainText('"thermal": "light"');
    expect(await details.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
    await reach(memory);
    await capture('refreshed.png');
    await reach(summary);
    await capture('technical.png');
    if (width === 320) {
      await details.evaluate(node => node.scrollIntoView({ block: 'end', behavior: 'instant' }));
      await capture('technical-end.png');
      await expectReportEnd(details);
      await reach(summary);
    }
    await summary.tap();
    await expect(details).toBeHidden();
    expect(await page.evaluate(() => Reflect.get(window, 'workloadCommands') as string[])).toEqual([]);
    expect(hub.recording.foreignRequests).toBe(0);
    expect(watch.pageErrors).toEqual([]);
  });
}
