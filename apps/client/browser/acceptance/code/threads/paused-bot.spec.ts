import type { Page } from '@playwright/test';
import { aBot, aTrigger } from '../../../../src/lib/code/bots/bots.fixture';
import { onOperations } from '../../../gallery/steps';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1440, height: 960 } });

const paused = aBot({ name: 'Issue triage', state: 'PAUSED', skippedWhilePaused: 1, nextAt: null, upcoming: [] });

async function installBot(page: Page) {
  const attempts: string[] = [];
  const writes = ['CodeBotAskers', 'CodeFixedBotAskers', 'CodeBotResume', 'CodeFixedBotResume', 'CodeBotDelete'];
  await onOperations(page, writes, async route => {
    attempts.push(route.request().url());
    await route.abort();
  });
  const devices = { edges: [{ node: { id: 'dev-1', name: 'studio-mac' } }] };
  await onOperations(page, ['CodeBots'], route => route.fulfill({ json: { data: { bots: [paused], devices } } }));
  const denied = aTrigger({ author: '2002', authorLogin: 'visitor', outcome: 'REFUSED', reason: 'NOT_ON_LIST', thread: null });
  const nodes = [
    aTrigger({ id: '3', reference: '#73', outcome: 'SKIPPED', reason: 'PAUSED', thread: null }),
    { ...denied, id: '2', reference: '#72' },
    { ...denied, id: '1', reference: '#71', authorLogin: 'old-login', at: '2026-12-07T07:30:00Z' },
  ];
  await onOperations(page, ['CodeBotTriggers'], route => route.fulfill({ json: { data: { botTriggers: { nodes } } } }));
  return attempts;
}

async function capture(page: Page, name: string) {
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function inspectHistory(page: Page, tab: string) {
  const home = page.getByRole('tabpanel', { name: paused.name });
  await expect(home.getByText('Paused', { exact: true })).toBeVisible();
  const strangers = home.getByRole('region', { name: 'Not on the list' });
  await expect(strangers.getByRole('listitem')).toHaveCount(1);
  await expect(strangers).toContainText('visitor');
  await expect(strangers).toContainText('#2002');
  await expect(strangers).toContainText('Asked 2 times');
  const closed = home.getByRole('button', { name: /^Closed\s*1$/ });
  await expect(closed).toHaveAttribute('aria-expanded', 'false');
  const skipped = home.getByText('Mention #73', { exact: true });
  await expect(skipped).toHaveCount(0);
  await strangers.getByRole('button', { name: 'Add to Who may ask' }).focus();
  await page.keyboard.press(tab);
  await expect(closed).toBeFocused();
  await expect(closed).toHaveCSS('outline-style', 'solid');
  await expect(closed).toBeInViewport({ ratio: 1 });
  await capture(page, 'paused');
  await page.keyboard.press('Enter');
  await expect(closed).toHaveAttribute('aria-expanded', 'true');
  await expect(skipped).toBeInViewport({ ratio: 1 });
  await expect(home.getByText(/Skipped: the bot is paused/)).toBeVisible();
  await expect(closed).toBeFocused();
  await capture(page, 'skipped');
  await page.keyboard.press('Space');
  await expect(skipped).toHaveCount(0);
  await expect(closed).toHaveAttribute('aria-expanded', 'false');
}

for (const theme of ['dark', 'light']) {
  test('DS-10: inspect a paused bot without granting access to a login in ' + theme, async ({ page, context, watch, browserName }) => {
    await installDesktopShell(context, EVERY_STATE);
    const attempts = await installBot(page);
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/code');
    const row = page.getByRole('button', { name: /Issue triage.*Paused.*1 skipped while paused/ });
    await row.scrollIntoViewIfNeeded();
    await row.press('Enter');
    await expect(row).toHaveAttribute('aria-current', 'true');
    const article = page.getByRole('article', { name: paused.name });
    await expect(article.getByRole('button', { name: 'Resume' })).toBeEnabled();
    await expect(article.getByRole('button', { name: 'Stop the run' })).toHaveCount(0);
    await expect(article.getByRole('heading', { name: 'Runs on studio-mac' })).toBeVisible();
    await expect(page.getByRole('tab', { name: paused.name })).toHaveAttribute('aria-selected', 'true');
    await page.evaluate(() => document.fonts.ready);
    await inspectHistory(page, browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
    const allowed = article.getByRole('region', { name: 'Who may ask' });
    const field = allowed.getByRole('textbox', { name: 'GitHub account ID to add' });
    await field.fill('@visitor');
    await field.press('Enter');
    const alert = allowed.getByRole('alert');
    await expect(alert).toHaveText('Write the numeric ID of the account, not its login: the gate compares only the number.');
    await expect(field).toHaveValue('@visitor');
    await expect(field).toHaveAttribute('aria-invalid', 'true');
    await expect(field).toBeFocused();
    await expect(allowed.getByRole('listitem')).toHaveCount(1);
    await expect(allowed.getByRole('listitem')).toContainText('#1001');
    await alert.scrollIntoViewIfNeeded();
    await expect(alert).toBeInViewport({ ratio: 1 });
    await expect(field).toBeInViewport({ ratio: 1 });
    await capture(page, 'invalid-login');
    expect(attempts).toEqual([]);
    expect(watch.pageErrors).toEqual([]);
  });
}
