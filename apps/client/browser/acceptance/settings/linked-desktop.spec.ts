import type { Page } from '@playwright/test';
import { standInShell } from '../../design/shell';
import { section } from '../../gallery/steps';
import { BEARER_TOKEN, HUB_ORIGIN } from '../../synthetic/access';
import { expect, test } from '../../test-hub';

test.use({
  signedIn: true, reducedMotion: 'reduce',
  userAgent: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15',
});

// The local link belongs to a different hub. A settings read is safe, a change is not.
function linkedDesktop(theme: string): void {
  localStorage.setItem('anima.theme', theme);
  const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
    invoke: (command: string, args?: Record<string, unknown>) => Promise<unknown>;
  };
  const invoke = shell.invoke;
  let reads = 0;
  shell.invoke = async (command, args) => {
    if (command === 'link_leave') {
      sessionStorage.setItem('leaves', String(Number(sessionStorage.getItem('leaves')) + 1));
      throw Object.assign(new Error('busy'), { code: 'busy' });
    }
    if ((command === 'link_ports' && args?.port !== undefined) || (command === 'link_access' && args?.ports !== undefined)) {
      sessionStorage.setItem('attemptedChange', command);
      throw new Error('No local changes allowed');
    }
    if (command !== 'link_access') return invoke(command, args);
    reads += 1;
    if (reads === 1) throw Object.assign(new Error('busy'), { code: 'busy' });
    return {
      configured: false, desktop: true, username: 'fixture', selected: [],
      listening: [5900], ready: [], open: [], notes: [],
    };
  };
}

async function openPanel(page: Page, width: number, theme: string, id: string) {
  await page.setViewportSize({ width, height: 800 });
  await page.context().addInitScript(standInShell, { origin: HUB_ORIGIN, port: 41000, linkKey: 'fixture', token: BEARER_TOKEN });
  await page.context().addInitScript(linkedDesktop, theme);
  await page.goto('/settings#settings-' + id);
  await expect(page.getByRole('navigation', { name: 'Settings sections' })).toBeVisible();
  await page.evaluate(async () => { await document.fonts.ready; });
}

const busy = 'Another link change is running. Wait for it.';
const mismatch = 'Connect this computer to this hub before setting up remote access.';
const capture = (page: Page, name: string) => page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });

for (const [width, theme] of [[920, 'dark'], [1280, 'light']] as const) {
  test(`FRN-005: cancel leaving the linked desktop and retain the link after a refusal at ${width}px`, async ({ page, watch }) => {
    await openPanel(page, width, theme, 'hub');
    const hub = section(page, 'Hub');
    const status = hub.getByText('Up: direct, 4 ms.', { exact: true });
    const leave = hub.getByRole('button', { name: 'Leave this hub' });
    await leave.scrollIntoViewIfNeeded();
    await expect(status).toBeInViewport({ ratio: 1 });
    await expect(leave).toBeInViewport({ ratio: 1 });
    await capture(page, 'linked');
    await leave.press('Enter');
    const dialog = page.getByRole('dialog', { name: 'Leave this hub?' });
    const cancel = dialog.getByRole('button', { name: 'Cancel' });
    await expect(cancel).toBeFocused();
    await expect(dialog).toHaveAccessibleDescription(/Rejoining needs a new invite/);
    await page.keyboard.press('Escape');
    await expect(dialog).toBeHidden();
    await expect(leave).toBeFocused();
    expect(await page.evaluate(() => sessionStorage.getItem('leaves'))).toBeNull();
    await page.keyboard.press('Enter');
    const confirm = dialog.getByRole('button', { name: 'Leave this hub' });
    await expect(cancel).toBeFocused();
    await confirm.press('Enter');
    await expect(dialog.getByRole('alert')).toHaveText(busy);
    await expect(confirm).toBeEnabled();
    await expect(dialog).toBeInViewport({ ratio: 1 });
    await capture(page, 'leave-refused');
    await cancel.click();
    await expect(dialog).toBeHidden();
    await expect(status).toBeVisible();
    expect(await page.evaluate(() => sessionStorage.getItem('leaves'))).toBe('1');
    expect(await page.evaluate(() => localStorage.getItem('anima.hubAddress'))).toBe(HUB_ORIGIN);
    expect(watch.pageErrors).toEqual([]);
  });

  test(`HMD-049: retry desktop access status and block SSH changes for another hub at ${width}px`, async ({ page, watch }) => {
    await openPanel(page, width, theme, 'remote-access');
    const panel = section(page, 'Remote access');
    const alert = panel.getByRole('alert');
    const retry = panel.getByRole('button', { name: 'Retry status' });
    await expect(alert).toHaveText(busy);
    await expect(retry).toBeInViewport({ ratio: 1 });
    await capture(page, 'status-unavailable');
    await retry.press('Enter');
    await expect(alert).toHaveText(mismatch);
    const terminal = panel.getByRole('group', { name: 'Terminal · SSH' });
    const sharing = panel.getByRole('group', { name: 'Screen sharing' });
    await expect(terminal.getByRole('status')).toHaveText('Not enabled');
    await expect(sharing.getByRole('status')).toHaveText('Server detected · authentication not verified');
    const enable = terminal.getByRole('button', { name: 'Enable SSH' });
    await enable.press('Enter');
    await expect(terminal.getByRole('status')).toHaveText(mismatch);
    await expect(enable).toBeEnabled();
    await expect(enable).toBeInViewport({ ratio: 1 });
    await expect(sharing.getByRole('button', { name: 'Check again' })).toBeInViewport({ ratio: 1 });
    await capture(page, 'wrong-hub');
    await sharing.getByRole('button', { name: 'Check again' }).click();
    // Per-port actions replace the read alert with a status on each affected connection.
    await expect(sharing.getByRole('status')).toHaveText(mismatch);
    await expect(terminal.getByRole('status')).toHaveText(mismatch);
    await expect(alert).toHaveCount(0);
    await expect(retry).toHaveCount(0);
    await expect(sharing.getByRole('button', { name: 'Check again' })).toBeEnabled();
    expect(await page.evaluate(() => sessionStorage.getItem('attemptedChange'))).toBeNull();
    expect(watch.pageErrors).toEqual([]);
  });
}
