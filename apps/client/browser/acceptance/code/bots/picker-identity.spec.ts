import type { BrowserContext, Locator, Page } from '@playwright/test';
import { installCodeAnswers } from '../../../gallery/code-phone/answers';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { expect, test } from '../../../test-hub';

const shared = { fullName: 'team/shared', archived: false, gone: false };
const projects = [
  { id: 'scratch', name: 'Notes', group: null, repositories: [{ ...shared, id: 'notes', fullName: 'team/notes' }] },
  { id: 'review', name: 'Audit', group: { id: 'b', name: 'Quality' }, repositories: [
    { ...shared, id: 'audit-copy' }, { ...shared, id: 'old', fullName: 'team/old', archived: true },
  ] },
  { id: 'build', name: 'Pipeline', group: { id: 'a', name: 'Delivery' }, repositories: [
    { ...shared, id: 'build-copy' }, { ...shared, id: 'removed', fullName: 'team/removed', gone: true },
  ] },
];

async function syntheticChoices(context: BrowserContext) {
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
  const attempts: unknown[] = [];
  await context.route(HUB_ORIGIN + '/graphql', async route => {
    const body = route.request().postDataJSON() as { query?: string; variables?: { input: unknown } };
    if (body.query?.includes('query CodeBotChoices')) {
      const data = { projects: { edges: projects.map(node => ({ node })) }, devices: { edges: [] }, agentThreadStartTargets: [] };
      return route.fulfill({ json: { data } });
    }
    if (!body.query?.includes('mutation CodeBotMake')) return route.fallback();
    attempts.push(body.variables?.input);
    return route.fulfill({ json: { errors: [{ message: 'Not allowed', extensions: { code: 'FORBIDDEN' } }] } });
  });
  return attempts;
}

async function capture(page: Page, name: string) {
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function program(sheet: Locator) {
  const chip = sheet.getByRole('button', { name: /^Program:/ });
  const list = sheet.getByRole('listbox', { name: 'Program' });
  const claude = list.getByRole('option', { name: 'Claude Code' });
  const codex = list.getByRole('option', { name: 'Codex' });
  await chip.press('ArrowDown');
  await expect(claude).toBeFocused();
  await sheet.page().keyboard.press('ArrowUp');
  await expect(codex).toBeFocused();
  await expect(codex).toHaveCSS('outline-style', 'solid');
  await expect(codex).toBeInViewport({ ratio: 1 });
  await expect(claude).toHaveAttribute('aria-selected', 'true');
  await expect(codex).toHaveAttribute('aria-selected', 'false');
  await capture(sheet.page(), 'program-pending');
  await sheet.page().keyboard.press('Escape');
  await expect(list).toBeHidden();
  await expect(chip).toBeFocused();
  await expect(chip).toHaveAccessibleName('Program: Claude Code');
  await expect(sheet.getByText(/Anima.ing starts the Claude Code/)).toBeVisible();
  await chip.press('Enter');
  await codex.click();
  await expect(chip).toBeFocused();
  await expect(chip).toHaveAccessibleName('Program: Codex');
  await expect(sheet.getByText(/Anima.ing runs the Codex/)).toBeVisible();
}

async function repository(sheet: Locator) {
  const chip = sheet.getByRole('button', { name: /^Repository:/ });
  const list = sheet.getByRole('listbox', { name: 'Repositories' });
  const search = sheet.getByRole('textbox', { name: 'Search repositories' });
  await chip.press('Enter');
  await expect(search).toBeFocused();
  await expect(list.getByRole('option')).toHaveText(['team/shared', 'team/shared', 'team/notes']);
  const groups = list.getByRole('group');
  await expect(groups).toHaveCount(3);
  await expect(groups.nth(0)).toHaveAccessibleName('Delivery');
  await expect(groups.nth(1)).toHaveAccessibleName('Quality');
  await expect(groups.nth(2)).toHaveAccessibleName('Ungrouped');
  await search.fill('team/old');
  await expect(sheet.getByText('No repository matches.')).toBeVisible();
  await search.press('Enter');
  await expect(search).toBeFocused();
  await expect(chip).toHaveAccessibleName('Repository: Choose a repository');
  await capture(sheet.page(), 'archived-empty');
  await search.fill('  AuDiT  ');
  await expect(list.getByRole('option')).toHaveCount(1);
  await expect(list.getByRole('group', { name: 'Quality' })).toBeVisible();
  await search.press('Enter');
  await expect(chip).toBeFocused();
  await expect(chip).toHaveAccessibleName('Repository: shared');
  await chip.press('ArrowDown');
  await expect(search).toHaveValue('');
  const selected = list.getByRole('group', { name: 'Quality' }).getByRole('option', { selected: true });
  await expect(selected).toHaveText('team/shared');
  await expect(list.getByRole('option', { selected: true })).toHaveCount(1);
  await search.fill('delivery');
  await search.press('ArrowDown');
  const alternative = list.getByRole('group', { name: 'Delivery' }).getByRole('option');
  await expect(alternative).toBeFocused();
  await expect(alternative).toHaveAttribute('aria-selected', 'false');
  await expect(alternative).toBeInViewport({ ratio: 1 });
  await capture(sheet.page(), 'same-name-alternative');
  await sheet.page().keyboard.press('Escape');
  await expect(chip).toBeFocused();
  await chip.press('Enter');
  await expect(search).toHaveValue('');
  await expect(selected).toBeInViewport({ ratio: 1 });
  await capture(sheet.page(), 'retained-project');
  await search.press('Escape');
  await expect(chip).toBeFocused();
}

async function expectCreateFocus(create: Locator) {
  await expect(create).toBeFocused();
  await expect(create).toBeInViewport({ ratio: 1 });
  expect(await create.evaluate(node => node.matches(':focus-visible'))).toBe(true);
  await expect(create).toHaveCSS('outline-style', 'solid');
  expect(await create.evaluate(node => parseFloat(getComputedStyle(node).outlineWidth))).toBeGreaterThanOrEqual(2);
}

async function submitByKeyboard(sheet: Locator) {
  const keyboard = sheet.page().keyboard;
  const cancel = sheet.getByRole('button', { name: 'Cancel' });
  const create = sheet.getByRole('button', { name: /^Create/ });
  // Start where Escape returned focus. The modal handles plain Tab on every engine.
  for (let step = 0; step < 12; step++) {
    await keyboard.press('Tab');
    if (await cancel.evaluate(node => node === document.activeElement)) break;
  }
  await expect(cancel).toBeFocused();
  await keyboard.press('Tab');
  await expectCreateFocus(create);
  await keyboard.press('Enter');
  await expect(sheet.getByRole('alert')).toContainText('The hub refused');
  await expect(create).toBeEnabled();
  await expectCreateFocus(create);
}

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1280, height: 900 } });

for (const theme of ['light', 'dark'] as const) {
  test('THR-293: cancel a duplicate repository choice and retain the bot program in ' + theme, async ({ context, page, hub, watch }) => {
    const attempts = await syntheticChoices(context);
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/code');
    await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
    await page.getByRole('button', { name: 'New bot' }).press('Enter');
    await page.getByRole('menuitem', { name: 'Start from scratch' }).press('Enter');
    const sheet = page.getByRole('dialog', { name: 'New bot' });
    await sheet.getByRole('textbox', { name: 'Name' }).fill('review-check');
    const instructions = sheet.getByRole('textbox', { name: 'What it does' });
    await instructions.fill('Review the pending changes.');
    await page.evaluate(() => document.fonts.ready);
    await program(sheet);
    await repository(sheet);
    expect(attempts).toEqual([]);
    await submitByKeyboard(sheet);
    expect(attempts).toEqual([expect.objectContaining({ projectId: 'review', repositoryId: 'audit-copy', program: 'codex' })]);
    await expect(sheet.getByRole('button', { name: 'Repository: shared' })).toBeVisible();
    await expect(sheet.getByRole('button', { name: 'Program: Codex' })).toBeVisible();
    await expect(instructions).toHaveValue('Review the pending changes.');
    await capture(page, 'draft-after-refusal');
    await sheet.getByRole('button', { name: 'Cancel' }).click();
    await expect(sheet).toBeHidden();
    expect(hub.recording.foreignRequests).toBe(0);
    expect(watch.pageErrors).toEqual([]);
  });
}
