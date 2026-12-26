import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { activityFixture } from '../../../gallery/hosting/applications/fixtures/activity';

test.use({ signedIn: true, userAgent: 'Mozilla/5.0 (Linux; Android 14) Mobile', reducedMotion: 'reduce' });

async function remoteRunner(page: Page, theme: string) {
  const changes: string[] = [];
  let stopped = false;
  let release!: () => void;
  const first = new Promise<void>(resolve => { release = resolve; });
  await page.exposeFunction('syntheticWorkload', async (command: string, input: { action: string }) => {
    if (command !== 'android_workload') throw new Error('Unexpected command');
    if (input.action !== 'apps') {
      changes.push(input.action);
      if (changes.length === 1) {
        await first;
        throw new Error('Synthetic refusal details');
      }
      stopped = true;
    }
    return {
      name: stopped ? '' : 'remote', state: stopped ? 'stopped' : 'running', completed: 12, remoteAvailable: true,
      installed: ['valkey'], bundled: ['valkey', 'caddy'], running: stopped ? [] : ['valkey'], linuxAvailable: true,
    };
  });
  await page.addInitScript(mode => {
    localStorage.setItem('anima.theme', mode);
    Reflect.set(window, '__TAURI_INTERNALS__', { invoke: Reflect.get(window, 'syntheticWorkload') });
  }, theme);
  await activityFixture(page);
  await page.goto('/hosting');
  return { changes, release };
}

async function reachable(control: Locator) {
  await control.evaluate(node => node.scrollIntoView({ block: 'center' }));
  expect(await control.evaluate(node => {
    const box = node.getBoundingClientRect();
    return box.height >= 44 && box.left >= 0 && box.right <= innerWidth && node.scrollWidth <= node.clientWidth &&
      [0.1, 0.9].every(x => node.contains(document.elementFromPoint(box.x + x * box.width, box.y + box.height / 2)));
  })).toBe(true);
}

for (const [width, scale] of [[320, 200], [390, 100], [1280, 100]] as const) {
  const phone = width < 768;
  test.describe(`Android remote deployments at ${width}px and ${scale}% text`, () => {
    test.use({ hasTouch: phone, viewport: { width, height: width === 320 ? 640 : 844 } });
    test('keep the remote workload after a refused stop and allow one deliberate retry', async ({ page, watch }, info) => {
      const { changes, release } = await remoteRunner(page, width === 390 ? 'light' : 'dark');
      const apps = page.getByRole('region', { name: 'Android applications' });
      const stop = apps.getByRole('button', { name: 'Stop remote deployments and all workloads' });
      const status = apps.getByRole('status');
      await expect(status).toContainText('Remote deployments · valkey · running · 12 completed');
      await page.evaluate(async size => {
        document.documentElement.style.fontSize = String(size) + '%';
        await document.fonts.ready;
      }, scale);
      await stop.evaluate(node => node.scrollIntoView({ block: 'center' }));
      const capture = (name: string) => page.screenshot({ path: info.outputPath(name + '.png'), scale: 'css' });
      await capture('running');
      if (phone) await reachable(stop);
      else {
        await apps.focus();
        await page.keyboard.press(info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
        await expect(stop).toBeFocused();
      }
      const activate = () => phone ? stop.tap() : page.keyboard.press('Enter');
      await activate();
      try {
        await expect(stop).toBeDisabled();
        await expect(stop).toHaveAttribute('aria-busy', 'true');
        await expect.poll(() => changes.length).toBe(1);
        if (!phone) {
          await expect(stop).toBeFocused({ timeout: 1500 });
          await page.keyboard.press('Enter');
        }
      } finally {
        release();
      }
      const alert = apps.getByRole('alert');
      await expect(alert).toContainText('Could not complete the change');
      await expect(apps).not.toContainText('Synthetic refusal details');
      await expect(apps.getByText('Running remotely')).toBeVisible();
      await expect(stop).toBeEnabled();
      if (phone) await revealMessage(alert);
      await capture('refused');
      if (phone) await reachable(stop);
      else await expect(stop).toBeFocused();
      expect(changes).toEqual(['stop']);
      await activate();
      await expect(stop).toHaveCount(0);
      await expect(status).toHaveCount(0);
      await expect(alert).toHaveCount(0);
      const start = apps.getByRole('button', { name: 'Start', exact: true });
      await expect(start).toBeEnabled();
      if (phone) await reachable(start);
      await expect(apps).toContainText('Valkey 9.0.8');
      if (!phone) await expect(apps).toBeFocused({ timeout: 1500 });
      await capture('stopped');
      expect(changes).toEqual(['stop', 'stop']);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

async function revealMessage(alert: Locator) {
  await alert.evaluate(node => node.scrollIntoView({ block: 'start' }));
  expect(await alert.evaluate(node => {
    const box = node.getBoundingClientRect();
    return [box.top + 1, box.bottom - 1].every(y => node.contains(document.elementFromPoint(box.x + box.width / 2, y)));
  })).toBe(true);
}
