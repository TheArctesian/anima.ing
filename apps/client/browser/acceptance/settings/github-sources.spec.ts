import type { Locator, Page } from '@playwright/test';
import { openSettings, section } from '../../gallery/steps';
import { HUB_ORIGIN } from '../../synthetic/access';
import { expect, test } from '../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const failure = 'The installation is no longer available.';
const startedAt = '2026-12-20T09:14:00Z';
const account = {
  id: 'studio', label: 'Example Studio', instanceKey: 'studio', sourceKey: 'github',
  health: 'NEEDS_RECONNECT', syncing: false, pausedBy: null, lastSyncAt: null, lastError: failure,
  runs: [{
    id: 'run1', trigger: 'SCHEDULE', startedAt, endedAt: '2026-12-20T09:14:10Z',
    outcome: 'FAILED', inserted: 0, changed: 0, unchanged: 12, removed: 0, error: failure,
  }],
};

const answers: Record<string, object> = {
  Sources: { sources: [{ key: 'github', name: 'GitHub', accounts: [account] }] },
  GithubBrowserFlow: { sources: [{ key: 'github', connectPageUrl: HUB_ORIGIN + '/connect/github' }] },
  GithubConnect: { githubConnect: {
    id: 'expired', phase: 'FAILED', failure: 'EXPIRED', startedBy: 'USER', expiresAt: startedAt,
    pageUrl: HUB_ORIGIN + '/connect/github', appSlug: null, ownerLogin: null,
    installUrl: null, appSettingsUrl: null, message: null, account: null,
  } },
};

async function openSource(page: Page, theme: string) {
  const unexpected: string[] = [];
  page.on('popup', () => unexpected.push('popup'));
  await page.route('**/graphql', async route => {
    if (route.request().method() !== 'POST') return route.fallback();
    const { query } = route.request().postDataJSON() as { query: string };
    const name = /^\s*(?:query|mutation)\s+(\w+)/u.exec(query)?.[1] ?? '';
    if (/^\s*mutation\b/u.test(query) && /Github|SourceAccount/u.test(name)) {
      unexpected.push(name);
      return route.abort();
    }
    if (!Object.hasOwn(answers, name)) return route.fallback();
    await route.fulfill({ json: { data: answers[name] } });
  });
  await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
  await openSettings(page, 'Integrations');
  await section(page, 'Integrations').locator('.list').getByRole('button', { name: 'GitHub' }).click();
  const detail = section(page, 'GitHub');
  await expect(detail.getByText('Needs reconnect', { exact: true })).toBeVisible();
  await expect(detail.getByText('Last error: ' + failure)).toBeVisible();
  await page.evaluate(() => document.fonts.ready);
  return { detail, unexpected };
}

async function capture(target: Locator, name: string) {
  await expect(target).toBeInViewport({ ratio: 0.99 });
  expect(await target.evaluate(node => {
    const { x, y, width, height } = node.getBoundingClientRect();
    return node.contains(document.elementFromPoint(x + width / 2, y + height / 2));
  })).toBe(true);
  await target.page().screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

test('SRC-003 SRC-005: inspect a failed sync and cancel a destructive choice at phone width', async ({ page, browserName, watch }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  const { detail, unexpected } = await openSource(page, 'dark');
  const recent = detail.getByRole('button', { name: 'Recent syncs' });
  await recent.click();
  await expect(recent).toHaveAttribute('aria-expanded', 'true');
  const runs = detail.getByRole('list', { name: 'Recent syncs' });
  await expect(runs).toContainText(/On schedule.*Failed\./u);
  await expect(runs).toContainText('Unchanged 12');
  await runs.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await capture(runs.getByText(failure, { exact: true }), 'failed-sync');
  await recent.press('Enter');
  await expect(recent).toHaveAttribute('aria-expanded', 'false');

  const disconnect = detail.getByRole('button', { name: 'Disconnect', exact: true });
  await detail.getByRole('button', { name: 'Pause', exact: true }).focus();
  await page.keyboard.press(browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
  await expect(disconnect).toBeFocused();
  await page.keyboard.press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Disconnect Example Studio' });
  const keep = dialog.getByRole('radio', { name: 'Keep the records' });
  const cancel = dialog.getByRole('button', { name: 'Cancel', exact: true });
  await expect(keep).toBeChecked();
  await expect(cancel).toBeFocused();
  await capture(cancel, 'safe-default');
  await dialog.getByRole('radio', { name: 'Delete the records' }).check();
  await expect(keep).not.toBeChecked();
  await expect(dialog.getByRole('radio', { name: 'Delete the records' })).toBeChecked();
  await page.keyboard.press('Escape');
  await expect(dialog).toBeHidden();
  await expect(disconnect).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(keep).toBeChecked();
  await cancel.click();
  await expect(dialog).toBeHidden();
  await expect(detail.getByText('Last error: ' + failure)).toBeVisible();
  expect(unexpected).toEqual([]);
  expect(watch.pageErrors).toEqual([]);
});

test('PRJ-018 PRJ-041: recover from an expired GitHub attempt without sending an invalid draft', async ({ page, watch }) => {
  await page.setViewportSize({ width: 858, height: 900 });
  const { detail, unexpected } = await openSource(page, 'light');
  const message = detail.getByText('The connection timed out. Press Connect GitHub.', { exact: true });
  await expect(message).toBeVisible();
  await expect(detail.getByRole('button', { name: 'Continue in browser' })).toHaveCount(0);
  await expect(detail.getByRole('button', { name: 'Connect GitHub' })).toBeEnabled();
  const manual = detail.getByRole('button', { name: 'Use key file' });
  await manual.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await capture(manual, 'expired');
  await manual.press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Connect GitHub' });
  const name = dialog.getByLabel('Name', { exact: true });
  const app = dialog.getByLabel('App ID', { exact: true });
  const key = dialog.getByLabel('Private key', { exact: true });
  await name.fill('Test integration');
  await app.fill('wrong');
  await dialog.getByRole('button', { name: 'Connect', exact: true }).press('Enter');
  await expect(app).toBeFocused();
  await expect(app).toHaveAccessibleDescription('The App ID is digits only.');
  await expect(key).toHaveAttribute('aria-invalid', 'true');
  await expect(key).toHaveAttribute('type', 'password');
  await capture(app, 'invalid-id');
  await key.fill('synthetic-placeholder');
  await page.keyboard.press('Escape');
  await expect(dialog).toBeHidden();
  await expect(manual).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(name).toHaveValue('');
  await expect(key).toHaveValue('');
  await expect(app).toHaveAttribute('aria-invalid', 'false');
  await dialog.getByRole('button', { name: 'Cancel', exact: true }).click();
  await expect(dialog).toBeHidden();
  await expect(message).toBeVisible();
  expect(unexpected).toEqual([]);
  expect(watch.pageErrors).toEqual([]);
});
