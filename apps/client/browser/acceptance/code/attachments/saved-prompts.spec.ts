import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { ON_TITLE } from '../../../gallery/code-shell/draft';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

test.use({ signedIn: true, viewport: { width: 1024, height: 720 } });

async function openSaved(page: Page, trigger: Locator) {
  await trigger.press('Enter');
  const menu = page.getByRole('dialog', { name: 'Add to message' });
  await expect(menu.getByRole('button', { name: 'Files', exact: true })).toBeFocused();
  await page.keyboard.press('ArrowUp');
  const summary = menu.getByText('Saved prompts', { exact: true });
  await expect(summary).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(menu.getByRole('button', { name: 'Save draft text' })).toBeEnabled();
  return menu;
}

for (const theme of ['dark', 'light'] as const) {
  test('DS-10: save, reuse and remove a Code prompt by keyboard in ' + theme, async ({ page, context, watch }, info) => {
    await installDesktopShell(context, EVERY_STATE);
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
    await page.goto('/code');
    const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
    await inbox.getByRole('button', { name: /Why does the gates run stop at limits/ }).first().click(ON_TITLE);
    const form = page.getByRole('form', { name: 'Composer', exact: true });
    const editor = form.getByRole('textbox');
    const trigger = form.getByRole('button', { name: 'Add to message', exact: true });
    const saved = 'Explain the failing checks and suggest a minimal fix.';
    await editor.fill(saved);
    const menu = await openSaved(page, trigger);
    await expect(menu.getByText('No saved prompts.')).toBeVisible();
    const save = menu.getByRole('button', { name: 'Save draft text' });
    await page.keyboard.press('ArrowDown');
    await expect(save).toBeFocused();
    await page.keyboard.press('Enter');
    await expect(menu.getByText('Draft text saved.')).toBeVisible();
    await expect(menu.getByText(saved)).toBeVisible();
    await page.keyboard.press('Enter');
    await expect(save).toBeEnabled();
    await expect(menu.getByRole('listitem')).toHaveCount(1);
    await page.keyboard.press('Escape');
    await expect(trigger).toBeFocused();
    await expect(editor).toHaveText(saved);
    await editor.fill('Start with the logs.');
    await openSaved(page, trigger);
    await expect(menu.getByText(saved)).toBeVisible();
    await page.keyboard.press('ArrowDown');
    await page.keyboard.press('ArrowDown');
    const insert = menu.getByRole('button', { name: 'Insert saved prompt 1' });
    await expect(insert).toBeFocused();
    await expect(insert).toBeInViewport({ ratio: 1 });
    await expect(insert).toHaveCSS('outline-style', 'solid');
    expect((await insert.boundingBox())?.height).toBeGreaterThanOrEqual(28);
    await page.screenshot({ path: info.outputPath('insert.png'), animations: 'disabled' });
    await page.keyboard.press('Enter');
    await expect(menu).toBeHidden();
    await expect(editor).toBeFocused();
    await expect(editor).toHaveText('Start with the logs. ' + saved, { useInnerText: true });
    await page.screenshot({ path: info.outputPath('draft.png'), animations: 'disabled' });
    await openSaved(page, trigger);
    await menu.getByRole('button', { name: 'Remove saved prompt 1' }).press('Enter');
    await expect(menu.getByText('No saved prompts.')).toBeVisible();
    await expect(menu.getByText('Saved prompts', { exact: true })).toBeFocused();
    await page.keyboard.press('Escape');
    await expect(trigger).toBeFocused();
    await expect(editor).toHaveText('Start with the logs. ' + saved, { useInnerText: true });
    expect(watch.pageErrors).toEqual([]);
  });
}
