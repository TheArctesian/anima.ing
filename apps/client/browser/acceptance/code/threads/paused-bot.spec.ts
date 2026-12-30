import type { Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1440, height: 960 } });

const visitorId = '2002';
const allowedId = '1001';
const paused = {
  id: 'bot-1', name: 'Issue triage', handle: '@anima-triage', program: 'claude_code', localModel: null, projectId: 'p1', repositoryId: 'r1',
  instructions: 'Read the new issues and label them.', events: ['MENTION'], workers: 2, workerCaution: 16,
  state: 'PAUSED', reason: null, reasonUntil: null, nextAt: null, upcoming: [],
  activeRun: null, activeWorkers: 0, skippedWhilePaused: 1, hubLoadWarning: false, revision: 3,
  createdAt: '2026-12-01T08:00:00Z', changedAt: '2026-12-01T08:00:00Z',
  place: { anyDevice: false, deviceId: 'dev-1', folder: '/w/anima' },
  schedule: { time: '09:00', days: ['MONDAY', 'TUESDAY', 'WEDNESDAY', 'THURSDAY', 'FRIDAY'], everyHours: null, timeZone: 'UTC' },
  askers: [{ account: '1001', login: 'octo' }],
  terms: { confirmedAt: '2026-12-01T08:00:00Z', revision: 3, program: 'claude_code', place: { anyDevice: false, deviceId: 'dev-1', folder: '/w/anima' } },
};

async function installBot(page: Page) {
  const attempts: string[] = [];
  const writes = ['CodeBotAskers', 'CodeFixedBotAskers', 'CodeBotResume', 'CodeFixedBotResume', 'CodeBotDelete'];
  await onOperations(page, writes, async route => {
    attempts.push(route.request().url());
    await route.abort();
  });
  const devices = { edges: [{ node: { id: 'dev-1', name: 'studio-mac' } }] };
  await onOperations(page, ['CodeBots'], route => route.fulfill({ json: { data: { bots: [paused], devices } } }));
  const trigger = {
    bot: paused.id, kind: 'MENTION', repositoryId: 'r1', at: '2026-12-08T07:30:00Z', thread: null,
  };
  const denied = { ...trigger, author: visitorId, authorLogin: 'visitor', outcome: 'REFUSED', reason: 'NOT_ON_LIST' };
  const nodes = [
    { ...trigger, author: allowedId, authorLogin: 'octo', id: '3', reference: '#73', outcome: 'SKIPPED', reason: 'PAUSED' },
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
  await expect(strangers).toContainText('#' + visitorId);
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
  await expect.poll(() => closed.evaluate(node => {
    const panel = node.closest('[role="tabpanel"]')?.getBoundingClientRect();
    if (!panel) return false;
    const box = node.getBoundingClientRect();
    const style = getComputedStyle(node);
    const ring = parseFloat(style.outlineWidth) + parseFloat(style.outlineOffset);
    return ring > 0 && box.left - ring >= panel.left && box.right + ring <= Math.min(panel.right, window.innerWidth);
  })).toBe(true);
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
    await expect(article.getByText('1 trigger came while the bot was paused. It did not start a run.')).toBeVisible();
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
    await expect(allowed.getByRole('listitem')).toContainText('#' + allowedId);
    await alert.scrollIntoViewIfNeeded();
    await expect(alert).toBeInViewport({ ratio: 1 });
    await expect(field).toBeInViewport({ ratio: 1 });
    await capture(page, 'invalid-login');
    expect(attempts).toEqual([]);
    expect(watch.pageErrors).toEqual([]);
  });
}
