import { expectPhoneFrame } from '../../../gallery/code-phone/phone-frame';
import type { Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../gallery/code-phone/answers';

test.use({
  signedIn: true, hasTouch: true, reducedMotion: 'reduce',
  userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
});

async function activate(button: Locator, keyboard: boolean) {
  await button.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await expect(button).toBeInViewport({ ratio: 0.99 });
  expect(await button.evaluate(node => node.clientHeight >= 44 && node.scrollWidth <= node.clientWidth)).toBe(true);
  if (keyboard) await button.press('Enter');
  else await button.tap();
}

async function checkPicker(dialog: Locator, project: Locator) {
  const close = dialog.getByRole('button', { name: 'Close', exact: true });
  const hit = await close.boundingBox();
  if (!hit) throw new Error('Missing close action');
  expect.soft(Math.min(hit.width, hit.height)).toBeGreaterThanOrEqual(44);
  const title = dialog.getByRole('heading', { name: 'Project & agent' });
  const size = await title.evaluate(node => ({ content: node.scrollHeight, available: node.clientHeight }));
  expect.soft(size.content).toBeLessThanOrEqual(size.available + 1);
  const label = project.getByText('Claude Code', { exact: true });
  expect.soft(await label.evaluate(node => {
    const text = document.createRange();
    text.selectNodeContents(node);
    return text.getClientRects().length;
  })).toBeLessThanOrEqual(2);
}

async function typeLongQuery(search: Locator) {
  await search.fill('absent-');
  await search.pressSequentially('folder');
  await expect(search).toHaveValue('absent-folder');
  await expect.poll(() => search.evaluate((field: HTMLInputElement) =>
    field.selectionStart === field.value.length && field.scrollWidth - field.scrollLeft <= field.clientWidth + 1,
  )).toBe(true);
}

async function clearQuery(dialog: Locator, search: Locator, keyboard: boolean) {
  const clear = dialog.getByRole('button', { name: 'Clear project search' });
  await clear.scrollIntoViewIfNeeded();
  await expect(clear).toBeInViewport({ ratio: 1 });
  const field = await search.boundingBox();
  const hit = await clear.boundingBox();
  if (!field || !hit) throw new Error('Missing project search controls');
  expect(Math.min(hit.width, hit.height)).toBeGreaterThanOrEqual(44);
  expect(field.x + field.width).toBeLessThanOrEqual(hit.x);
  if (keyboard) {
    await search.press(test.info().project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
    await expect(clear).toBeFocused();
    await search.page().keyboard.press('Enter');
  } else await clear.tap();
  await expect(search).toBeFocused();
  await expect(search).toHaveValue('');
  await expect(clear).toHaveCount(0);
}

async function checkSelectedAccess(dialog: Locator, width: number) {
  await expect(dialog.getByLabel('Requested access')).toHaveValue('');
  if (width === 320) await checkAccessMachine(dialog, 'build-box');
  if (width === 568) {
    const access = dialog.getByLabel('Requested access');
    await expect(access).toBeInViewport({ ratio: 1 });
    expect(await access.evaluate(node => {
      const rect = node.getBoundingClientRect();
      return document.elementFromPoint(rect.left + rect.width / 2, rect.bottom - 2) === node;
    })).toBe(true);
    await expect(dialog.getByRole('button', { name: 'Done', exact: true })).toBeDisabled();
  }
}

for (const width of [320, 390, 600, 568]) {
  test(`DS-14: retain the selected project while browsing and filtering at ${width}px`, async ({ page, context, watch }, info) => {
    const height = width === 568 ? 320 : 844;
    const keyboard = width === 600;
    await page.setViewportSize({ width, height });
    await context.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 390 ? 'light' : 'dark');
    await installDesktopShell(context, EVERY_STATE);
    await installCodeAnswers(context);
    await page.goto('/code');
    await page.getByRole('button', { name: 'New thread', exact: true }).click();
    await page.getByRole('button', { name: 'Choose project' }).click();
    const dialog = page.getByRole('dialog', { name: 'Project & agent' });
    const search = dialog.getByRole('searchbox', { name: 'Find a project' });
    await expect(search).toHaveValue('');
    if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    await page.evaluate(() => document.fonts.ready);
    const pick = (name: string) => activate(dialog.getByRole('button', { name, exact: true }), keyboard);
    const project = dialog.getByRole('button', { name: /srv\/work\/anima/ });
    await expect(project).toBeVisible();
    await pick('Browse folders');
    await pick('srv');
    await pick('work');
    await expect(project).toHaveCount(0);
    await pick('anima');
    await activate(project, keyboard);
    await expect(project).toHaveAttribute('aria-pressed', 'true');
    await checkSelectedAccess(dialog, width);
    await page.screenshot({ path: info.outputPath('chosen.png') });
    await checkPicker(dialog, project);
    await checkProjectAction(dialog.getByRole('button', { name: 'Refresh targets' }));
    await checkProjectAction(dialog.getByRole('button', { name: 'Done', exact: true }));
    await pick('Up one folder');
    await expect(project).toHaveCount(0);
    const selected = dialog.getByRole('status').filter({ hasText: /Selected .*srv\/work\/anima/ });
    await expect(selected).toBeVisible();
    await search.fill('ANIMA srv');
    await expect(project).toHaveAttribute('aria-pressed', 'true');
    await expect(selected).toHaveCount(0);
    if (width === 390) await page.setViewportSize({ width, height: 440 });
    await typeLongQuery(search);
    await expect(search).toBeFocused();
    await expect(dialog.getByText(/No matches/)).toBeVisible();
    await expect(selected).toBeVisible();
    await selected.evaluate(node => node.scrollIntoView({ block: 'center' }));
    await page.screenshot({ path: info.outputPath('filtered.png') });
    expect(await selected.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
    await clearQuery(dialog, search, keyboard);
    if (width === 390) await page.setViewportSize({ width, height });
    await pick('Show all projects');
    await expect(project).toHaveAttribute('aria-pressed', 'true');
    expect(watch.pageErrors).toEqual([]);
  });
}

async function checkProjectAction(button: Locator) {
  await expect(button).toBeInViewport({ ratio: 1 });
  const target = await button.evaluate(node => {
    const rect = node.getBoundingClientRect();
    const label = document.createRange();
    label.selectNodeContents(node);
    return {
      // Firefox adds an empty trailing rectangle to the label.
      lines: [...label.getClientRects()].filter(box => box.width > 0 && box.height > 0).length,
      overflowY: node.scrollHeight - node.clientHeight,
      overflowX: node.scrollWidth - node.clientWidth,
      size: Math.min(rect.height, rect.width),
      clear: [rect.top + 2, rect.bottom - 2].every(y => node.contains(document.elementFromPoint(rect.left + rect.width / 2, y))),
    };
  });
  expect(target.lines).toBeGreaterThan(0);
  expect(target.lines).toBeLessThanOrEqual(2);
  expect(target.overflowY).toBe(0);
  expect(target.overflowX).toBe(0);
  expect(target.size).toBeGreaterThanOrEqual(44);
  expect(target.clear).toBe(true);
}

test('keep project actions in reach after selection and refresh', async ({ page, context, watch }, info) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await context.addInitScript(() => localStorage.setItem('anima.theme', 'light'));
  await page.emulateMedia({ colorScheme: 'light', reducedMotion: 'no-preference' });
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
  await page.goto('/code');
  await page.getByRole('button', { name: 'New thread', exact: true }).tap();
  await page.getByRole('button', { name: 'Choose project' }).tap();
  const dialog = page.getByRole('dialog', { name: 'Project & agent' });
  const project = dialog.getByRole('button', { name: /srv\/work\/anima/ });
  const access = dialog.getByRole('combobox', { name: 'Requested access' });
  const done = dialog.getByRole('button', { name: 'Done', exact: true });
  const refresh = dialog.getByRole('button', { name: 'Refresh targets' });
  await page.evaluate(() => document.fonts.ready);
  await project.tap();
  await expect(project).toHaveAttribute('aria-pressed', 'true');
  await expect(access).toHaveValue('');
  await expect(access).toBeInViewport({ ratio: 1 });
  await expect(done).toBeDisabled();
  await expect(refresh).toBeEnabled();
  await page.screenshot({ path: info.outputPath('selected.png'), scale: 'css' });
  await checkProjectAction(refresh);
  await checkProjectAction(done);
  const response = page.waitForResponse(result => result.request().postData()?.includes('MobileRemoteTargets') === true);
  await refresh.tap();
  expect((await response).ok()).toBe(true);
  await expect(refresh).toBeEnabled();
  await expect(project).toHaveAttribute('aria-pressed', 'true');
  await expect(access).toHaveValue('');
  await expect(access).toBeInViewport({ ratio: 1 });
  await access.selectOption('ask');
  await expect(done).toBeEnabled();
  await checkProjectAction(done);
  await checkProjectAction(refresh);
  await page.screenshot({ path: info.outputPath('ready.png'), scale: 'css' });
  await done.tap();
  await expect(dialog).toBeHidden();
  await expect(page.getByText('Supervised', { exact: true })).toBeVisible();
  expect(watch.pageErrors).toEqual([]);
});

function showPhoneKeyboard(height: number) {
  const area = window.visualViewport;
  if (!area) throw new Error('Missing visual viewport');
  Object.defineProperties(area, {
    offsetTop: { configurable: true, value: height ? 12 : 0 },
    height: { configurable: true, value: height || innerHeight },
  });
  area.dispatchEvent(new Event('resize'));
}

async function aboveKeyboard(control: Locator) {
  await expect.poll(() => control.evaluate(node => {
    const area = window.visualViewport;
    const { left, width, top, bottom } = node.getBoundingClientRect();
    return area && top >= area.offsetTop && bottom <= area.offsetTop + area.height &&
      [top + 2, bottom - 2].every(y => node.contains(document.elementFromPoint(left + width / 2, y)));
  })).toBe(true);
}

async function checkAccessMachine(dialog: Locator, machine: string) {
  const access = dialog.getByRole('combobox', { name: 'Requested access', exact: true });
  await expect(access).toHaveAccessibleDescription(machine);
  const id = await access.getAttribute('aria-describedby');
  const name = dialog.locator('[id="' + String(id) + '"]');
  await expect(name).toHaveText(machine);
  await aboveKeyboard(name);
  expect(await name.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
  const field = await access.boundingBox();
  const caption = await name.boundingBox();
  expect(caption && field && caption.y + caption.height <= field.y).toBe(true);
}

async function confirmWithKeyboard(dialog: Locator, first: Locator) {
  const page = dialog.page();
  await aboveKeyboard(first);
  await first.tap();
  await expect(first).toHaveAttribute('aria-pressed', 'true');
  const access = dialog.getByRole('combobox', { name: 'Requested access' });
  const done = dialog.getByRole('button', { name: 'Done', exact: true });
  await expect(access).toHaveValue('');
  await expect(done).toBeDisabled();
  await aboveKeyboard(access);
  // The last row before access belongs to build-box, even when studio-mac is selected.
  await expect(dialog.getByRole('button', { name: /srv\/work\/anima/ })).toHaveAttribute('aria-pressed', 'false');
  await checkAccessMachine(dialog, 'studio-mac');
  await access.selectOption('ask');
  await expect(access).toHaveValue('ask');
  await expect(done).toBeEnabled();
  await aboveKeyboard(done);
  await expect(page.locator('html')).toHaveAttribute('data-keyboard', '');
  await page.screenshot({ path: test.info().outputPath('access.png'), animations: 'disabled', scale: 'css' });
  await done.tap();
  await expect(dialog).toHaveCount(0);
  await page.evaluate(showPhoneKeyboard, 0);
  await expect(page.locator('html')).not.toHaveAttribute('data-keyboard', '');
}

for (const [width, height, visible] of [[390, 844, 380], [568, 320, 200]] as const) {
  test('DS-14: search projects above the phone keyboard at ' + width + 'px', async ({ page, context, watch }, info) => {
    await page.setViewportSize({ width, height });
    await installDesktopShell(context, EVERY_STATE);
    await installCodeAnswers(context);
    await page.goto('/code?new');
    if (width === 568) await page.addStyleTag({ content: ':root { --safe-inline-start: 44px; --safe-inline-end: 44px; --safe-block-end: 20px; }' });
    const draft = page.getByLabel('First prompt');
    await draft.fill('Keep the checkout total.');
    const choose = page.getByRole('button', { name: 'Choose project' });
    const dialog = page.getByRole('dialog', { name: 'Project & agent' });
    const search = dialog.getByRole('searchbox', { name: 'Find a project' });
    async function findProject() {
      await choose.tap();
      await search.tap();
      await page.evaluate(showPhoneKeyboard, visible);
      await expect(page.locator('html')).toHaveAttribute('data-keyboard', '');
      await page.keyboard.type('anima');
      await expect(search).toBeFocused();
    }
    await findProject();
    await expect(dialog.getByRole('button', { name: /srv\/work\/anima/ })).toBeVisible();
    await expectPhoneFrame(page);
    await page.screenshot({ path: info.outputPath('search.png'), animations: 'disabled', scale: 'css' });
    await aboveKeyboard(search);
    const first = dialog.getByRole('button', { name: /Users\/you\/anima Claude Code/i });
    await aboveKeyboard(first);
    expect(await first.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
    for (const name of ['Close', 'Refresh targets', 'Done']) await aboveKeyboard(dialog.getByRole('button', { name, exact: true }));
    if (width === 568) {
      const box = await dialog.boundingBox();
      expect(box && box.x >= 44 && box.x + box.width <= width - 44).toBe(true);
    }
    await page.evaluate(showPhoneKeyboard, 0);
    await expect(page.locator('html')).not.toHaveAttribute('data-keyboard', '');
    await dialog.getByRole('button', { name: 'Close', exact: true }).tap();
    await expect(dialog).toHaveCount(0);
    await expect(choose).toBeFocused();
    await expect(draft).toHaveValue('Keep the checkout total.');

    // Keep the keyboard open through selection to catch the footer covering the access field.
    await findProject();
    await confirmWithKeyboard(dialog, first);
    await expect(choose).toHaveAccessibleDescription('anima');
    await expect(page.getByRole('button', { name: 'Project and access' })).toHaveAccessibleDescription('studio-mac');
    await expect(page.getByText('Supervised', { exact: true })).toBeVisible();
    await expect(draft).toHaveValue('Keep the checkout total.');
    expect(watch.pageErrors).toEqual([]);
  });
}
