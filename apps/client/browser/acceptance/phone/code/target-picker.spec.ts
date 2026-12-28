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
    await expect(dialog.getByLabel('Requested access')).toHaveValue('');
    await page.screenshot({ path: info.outputPath('chosen.png') });
    if (width === 568) {
      const access = dialog.getByLabel('Requested access');
      await expect(access).toBeInViewport({ ratio: 1 });
      expect(await access.evaluate(node => {
        const rect = node.getBoundingClientRect();
        return document.elementFromPoint(rect.left + rect.width / 2, rect.bottom - 2) === node;
      })).toBe(true);
      await expect(dialog.getByRole('button', { name: 'Done', exact: true })).toBeDisabled();
    }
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
    await search.fill('absent-folder');
    await expect(search).toBeFocused();
    await expect(dialog.getByText(/No matches/)).toBeVisible();
    await expect(selected).toBeVisible();
    await selected.evaluate(node => node.scrollIntoView({ block: 'center' }));
    await page.screenshot({ path: info.outputPath('filtered.png') });
    expect(await selected.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
    await search.clear();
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
