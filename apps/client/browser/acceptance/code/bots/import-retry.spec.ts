import type { BrowserContext, Page } from '@playwright/test';
import type { CodeBotFieldsFragment as Bot } from '../../../../src/lib/hub/generated/graphql';
import { expect, test } from '../../../test-hub';
import { installCodeAnswers } from '../../../gallery/code-phone/answers';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../../synthetic/access';

test.use({ signedIn: true, reducedMotion: 'reduce' });

type ImportInput = Pick<Bot, 'name' | 'program' | 'projectId' | 'repositoryId' | 'instructions' | 'events' | 'workers'>;

// The synthetic hub supplies the preview. Hold the first write, then refuse only the second.
async function interceptImports(context: BrowserContext) {
  const attempts: ImportInput[] = [];
  let release!: () => void;
  const first = new Promise<void>(resolve => { release = resolve; });
  await context.route(HUB_ORIGIN + '/graphql', async route => {
    const body = route.request().postDataJSON() as { query: string; variables: { input: ImportInput } };
    if (!body.query.includes('mutation CodeBotMake')) return route.fallback();
    const input = body.variables.input;
    const attempt = attempts.push(input);
    if (attempt === 1) await first;
    if (attempt === 2) {
      return route.fulfill({ json: { errors: [{ message: 'Not allowed', extensions: { code: 'FORBIDDEN' } }] } });
    }
    const bot: Bot = {
      ...input, id: 'import-' + input.name, handle: '@anima-' + input.name,
      place: { anyDevice: false, deviceId: null, folder: null }, localModel: null, schedule: null,
      state: 'WAITING', terms: null, revision: 1, reason: null, reasonUntil: null,
      askers: [], upcoming: [], nextAt: null, activeRun: null, activeWorkers: 0,
      skippedWhilePaused: 0, workerCaution: 16, hubLoadWarning: false,
      createdAt: '2026-12-01T08:00:00Z', changedAt: '2026-12-01T08:00:00Z',
    };
    return route.fulfill({ json: { data: { makeBot: bot } } });
  });
  return { attempts, release };
}

async function preview(page: Page) {
  await page.goto('/code');
  await page.getByRole('button', { name: 'New bot' }).press('Enter');
  await page.getByRole('menuitem', { name: 'From a link…' }).press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Import bots' });
  await dialog.getByRole('textbox', { name: 'Link' }).fill('https://github.com/acme/anima/tree/main/.claude/agents');
  await dialog.getByRole('button', { name: 'Read the link' }).press('Enter');
  const review = page.getByRole('dialog', { name: 'Review the bots' });
  await review.getByRole('button', { name: /repository/i }).press('Enter');
  await page.getByRole('option', { name: 'acme/anima', exact: true }).click();
  await review.getByRole('checkbox', { name: /Make weekly-dependency/ }).press('Space');
  const name = review.getByRole('textbox', { name: 'Name of the bot from .claude/agents/triage.md' });
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  await expect(review.getByRole('alert')).toHaveText('A bot of the hub has this name.');
  const skipped = review.getByText('1 file gave no bot', { exact: true });
  await skipped.press('Enter');
  await expect(review.getByText(/No frontmatter with a name/u)).toBeVisible();
  await skipped.press('Enter');
  await expect(review.getByText(/No frontmatter with a name/u)).toBeHidden();
  await name.fill('issue-triage');
  await expect(review.getByRole('alert')).toHaveCount(0);
  return { review, name };
}

for (const [width, theme] of [[1280, 'dark'], [960, 'light']] as const) {
  test(`Retry only the refused bot after a partial import at ${width}px in ${theme}`, async ({ context, page, watch }, info) => {
    await page.setViewportSize({ width, height: 800 });
    await installDesktopShell(context, EVERY_STATE);
    await installCodeAnswers(context);
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    const { attempts, release } = await interceptImports(context);
    const { review, name } = await preview(page);
    await page.evaluate(() => document.fonts.ready);
    const submit = review.getByRole('button', { name: 'Make 2 bots' });
    expect(attempts).toEqual([]);
    await review.getByRole('button', { name: 'Back', exact: true }).focus();
    await page.keyboard.press(info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
    await expect(submit).toBeFocused();
    await page.keyboard.press('Enter');
    try {
      await expect.poll(() => attempts.length).toBe(1);
      await expect(submit).toBeDisabled();
      await expect(submit).toHaveAttribute('aria-busy', 'true');
      await expect(submit).toBeFocused();
      await page.keyboard.press('Enter');
      await page.screenshot({ path: info.outputPath('pending.png'), animations: 'disabled', scale: 'css' });
      expect(attempts.map(row => row.name)).toEqual(['code-reviewer']);
    } finally {
      release();
    }
    const refusal = review.getByRole('alert');
    await expect(refusal).toContainText('The hub refused');
    await expect(review.getByRole('status')).toHaveText('1 made. The others need a change.');
    await expect(review.getByRole('checkbox', { name: 'Make code-reviewer' })).not.toBeChecked();
    await expect(review.getByRole('checkbox', { name: 'Make issue-triage' })).toBeChecked();
    await expect(review.getByRole('checkbox', { name: /Make weekly-dependency/ })).not.toBeChecked();
    await expect(name).toHaveValue('issue-triage');
    const retry = review.getByRole('button', { name: 'Make 1 bot' });
    await page.screenshot({ path: info.outputPath('partial.png'), animations: 'disabled', scale: 'css' });
    await expect(refusal).toBeInViewport({ ratio: 1 });
    await expect(retry).toBeInViewport({ ratio: 1 });
    expect(attempts.map(row => row.name)).toEqual(['code-reviewer', 'issue-triage']);
    expect(attempts[1]).toMatchObject({ projectId: 'p1', repositoryId: 'r1', instructions: 'Label new issues.' });
    await expect(retry).toBeFocused();
    await page.keyboard.press('Enter');
    await expect(review).toBeHidden();
    expect(attempts).toHaveLength(3);
    expect(attempts[2]).toEqual(attempts[1]);
    const result = page.getByRole('article', { name: 'issue-triage' });
    await expect(result.getByRole('button', { name: 'Confirm the terms' })).toBeVisible();
    await page.screenshot({ path: info.outputPath('recovered.png'), animations: 'disabled', scale: 'css' });
    expect(watch.pageErrors).toEqual([]);
  });
}
