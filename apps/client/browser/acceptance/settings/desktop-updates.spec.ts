import type { Locator, Page } from '@playwright/test';
import { section } from '../../gallery/steps';
import { BEARER_TOKEN, HUB_ORIGIN } from '../../synthetic/access';
import { expect, test } from '../../test-hub';
import { expectUpdateDialog } from './update-dialog';

// An in-memory main window. No native command is forwarded, including restart and browser handoff.
async function desktop(page: Page, theme: string, nightly: boolean) {
  await page.clock.setFixedTime(new Date('2026-12-18T09:00:00Z'));
  await page.addInitScript(({ theme, nightly, token, origin }) => {
    localStorage.setItem('anima.hubAddress', origin);
    localStorage.setItem('anima.theme', theme);
    const calls = { opened: [] as string[], downloads: [] as number[], writes: [] as string[], restarts: 0 };
    const replies: Record<string, unknown> = {
      access_token_read: token, command_line_adopt: null, link_status: { joined: false }, agent_threads_list: [],
      'plugin:app|version': '1.0.0',
      'plugin:app|identifier': nightly ? 'ing.anima.desktop.nightly' : 'ing.anima.desktop',
    };
    Reflect.set(window, 'updateCalls', calls);
    Reflect.set(window, 'isTauri', true);
    Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined });
    Reflect.set(window, '__TAURI_INTERNALS__', {
      metadata: { currentWindow: { label: 'main' }, currentWebview: { windowLabel: 'main', label: 'main' } },
      transformCallback: () => 1,
      unregisterCallback: () => undefined,
      convertFileSrc: (path: string) => path,
      invoke: async (name: string, args: { url: string; rid: number }) => {
        if (Object.hasOwn(replies, name)) return replies[name];
        if (name === 'plugin:updater|check') return { rid: 11 + calls.downloads.length, version: '1.1.0', currentVersion: '1.0.0' };
        if (name === 'update_download') {
          calls.downloads.push(args.rid);
          if (calls.downloads.length === 1) throw Object.assign(new Error('synthetic-private-detail'), { code: 'signature' });
        } else if (name === 'update_restart_facts') {
          return { hidden: false, stops: ['remote-desktop'], hubHere: { state: 'absent' } };
        } else if (name === 'plugin:process|restart') {
          calls.restarts++;
          throw new Error('synthetic-private-detail');
        } else if (name === 'system_browser_open') {
          calls.opened.push(args.url);
          if (calls.opened.length === 1) throw new Error('synthetic-private-detail');
        } else if (name === 'command_line_read') {
          return { state: 'not-installed', folder: '/example/bin', path: '/example/bin/anima', create: false, onPath: true, profileLine: null };
        } else if (name === 'command_line_install' || name === 'command_line_remove') calls.writes.push(name);
        else if (!['plugin:resources|close', 'plugin:event|listen', 'plugin:event|unlisten', 'plugin:log|log', 'agent_runner_watch'].includes(name)) {
          throw Object.assign(new Error('Unsupported synthetic command'), { code: 'failed' });
        }
        return null;
      },
    });
  }, { theme, nightly, token: BEARER_TOKEN, origin: HUB_ORIGIN });
  await page.goto('/settings#settings-updates');
  const app = section(page, 'App and tools');
  await expect(app).toContainText('Anima.ing 1.0.0');
  await expect(app).toContainText('Update refused: its signature did not verify. Current version kept.');
  await expect(app).toContainText('Command line signed in with this app.');
  await expect(app.getByRole('switch', { name: 'Nightly updates' })).toBeVisible();
  return app;
}

function calls(page: Page) {
  return page.evaluate(() => Reflect.get(window, 'updateCalls') as {
    opened: string[]; downloads: number[]; writes: string[]; restarts: number;
  });
}

async function capture(page: Page, target: Locator, file: string) {
  await page.evaluate(async () => { await document.fonts.ready; });
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect(page.locator('body')).not.toContainText('synthetic-private-detail');
  await page.screenshot({ path: test.info().outputPath(file + '.png'), animations: 'disabled', scale: 'css' });
}

async function channel(page: Page, app: Locator, nightly: boolean) {
  const toggle = app.getByRole('switch', { name: 'Nightly updates' });
  await expect(toggle).toHaveAttribute('aria-checked', String(nightly));
  const target = nightly ? 'Stable' : 'Nightly';
  await toggle.press('Space');
  const dialog = page.getByRole('dialog', { name: 'Switch to ' + target.toLowerCase() + ' updates' });
  await expect(dialog.getByRole('button', { name: 'Close', exact: true }).filter({ hasText: 'Close' })).toBeFocused();
  await expect(dialog).toContainText(nightly ? 'Anima-Stable.AppImage' : 'copy the app to Applications');
  const download = dialog.getByRole('button', { name: 'Download ' + target });
  await download.press('Enter');
  await expect(dialog.getByRole('alert')).toHaveText('Could not open the download in your browser. Try again.');
  await expectUpdateDialog(dialog);
  await capture(page, download, 'handoff-refused');
  await download.press('Enter');
  await expect(dialog.getByRole('alert')).toHaveCount(0);
  const url = nightly ? 'https://releases.anima.ing/Anima-x86_64.AppImage' : 'https://nightly-releases.anima.ing/Anima.dmg';
  expect((await calls(page)).opened).toEqual([url, url]);
  await page.keyboard.press('Escape');
  await expect(dialog).toBeHidden();
  await expect(toggle).toBeFocused();
  await expect(toggle).toHaveAttribute('aria-checked', String(nightly));
}

for (const [theme, nightly, userAgent] of [
  ['dark', true, 'Mozilla/5.0 (X11; Linux x86_64)'],
  ['light', false, 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)'],
] as const) {
  test.describe('Desktop updates ' + theme, () => {
    test.use({ viewport: { width: 1280, height: 900 }, timezoneId: 'UTC', userAgent, reducedMotion: 'reduce', signedIn: true });
    test('UPD-002 UPD-013: retry a refused signature and retain the ready state after restart failure', async ({ page, hub, watch }) => {
      const app = await desktop(page, theme, nightly);
      const check = app.getByRole('button', { name: 'Check for updates' });
      await expect(check).toBeEnabled();
      await expect(page.getByRole('button', { name: 'Restart to update' })).toHaveCount(0);
      await capture(page, check, 'signature-refused');
      await check.press('Enter');
      const offer = page.getByRole('status').filter({ hasText: 'Anima 1.1.0 is ready' });
      await expect(offer).toContainText('Closes the remote desktop that this computer hosts.');
      await expect(offer).toContainText('Agent threads of the daemon continue.');
      await expect(check).toBeDisabled();
      expect((await calls(page)).restarts).toBe(0);
      const restart = offer.getByRole('button', { name: 'Restart to update' });
      await capture(page, restart, 'restart-impact');
      await restart.press('Enter');
      await expect(offer).toContainText('Could not restart. Quit and reopen Anima.ing.');
      await expect(restart).toBeEnabled();
      await capture(page, restart, 'restart-failed');
      await restart.press('Escape');
      await expect(restart).toHaveCount(0);
      await expect(app).toContainText('Anima 1.1.0 is ready — restart to update');
      expect(await calls(page)).toEqual({ opened: [], downloads: [11, 12], restarts: 1, writes: [] });
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });

    test('INS-006: cancel a proposed command path and retry the other channel without switching', async ({ page, hub, watch }) => {
      const app = await desktop(page, theme, nightly);
      const install = app.getByRole('button', { name: 'Install', exact: true });
      await expect(app.getByRole('button', { name: 'Remove', exact: true })).toBeDisabled();
      await install.press('Enter');
      await expect(app).toContainText('Install anima at /example/bin/anima?');
      const confirm = app.getByRole('button', { name: 'Confirm', exact: true });
      await expect(confirm).toBeFocused();
      await capture(page, confirm, 'command-path');
      await app.getByRole('button', { name: 'Cancel', exact: true }).press('Enter');
      await expect(install).toBeFocused();
      await expect(app).toContainText('Not installed. Install puts anima at /example/bin/anima.');
      await channel(page, app, nightly);
      expect((await calls(page)).writes).toEqual([]);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
