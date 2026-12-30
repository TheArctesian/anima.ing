import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { ON_TITLE } from '../../../gallery/code-shell/draft';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE, IDS } from '../../../gallery/threads/scenario';

test.use({ signedIn: true, reducedMotion: 'reduce', locale: 'en-US', viewport: { width: 1440, height: 900 } });

async function openMenu(page: Page, section: Locator) {
  // WebKit can select a word on secondary click. The card leaves selected text to the native menu.
  await section.click({ button: 'right', position: { x: 4, y: 4 } });
  await page.mouse.move(1, 1);
  const menu = page.getByRole('menu', { name: 'Choose what to show' });
  await expect(menu.getByRole('menuitemcheckbox', { name: 'Environment and worktree' })).toBeFocused();
  return menu;
}

async function readContext(page: Page, meter: Locator, tab: string) {
  await expect(meter).toContainText('50k / 200k');
  await meter.focus();
  await page.keyboard.press('Shift+' + tab);
  await expect(meter).not.toBeFocused();
  await page.keyboard.press(tab);
  await expect(meter).toBeFocused();
  await expect(meter).toHaveCSS('outline-style', 'solid');
  await expect(meter).not.toHaveCSS('outline-width', '0px');
  await expect(meter).toHaveAccessibleDescription('Context: 25% used · 50,000 of 200,000 tokens');
  const tip = page.getByRole('tooltip').filter({ hasText: 'Context: 25% used · 50,000 of 200,000 tokens' });
  await expect(tip).toBeInViewport({ ratio: 1 });
  return tip;
}

for (const theme of ['dark', 'light'] as const) {
  test(`DS-10: distinguish session totals from context and reset thread details in ${theme}`, async ({ page, context, browserName, watch }, info) => {
    const usage = { input: 72_000, output: 4_500, session_total: true, context: 50_000, window: 200_000 };
    const running = EVERY_STATE.running.map(row => row['id'] === IDS.talked ? { ...row, session: IDS.talked, usage } : row);
    await installDesktopShell(context, { ...EVERY_STATE, running });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/code');
    const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
    await inbox.getByRole('button', { name: /Why does the gates run stop at limits/ }).first().click(ON_TITLE);
    const details = page.getByRole('complementary', { name: 'Thread details' });
    const totals = details.getByRole('region', { name: 'Thread usage' });
    const heading = totals.getByRole('heading', { name: 'Thread usage' });
    const section = details.getByRole('region', { name: 'Context window' });
    await expect(heading).toBeVisible();
    await expect(totals.getByText('76,500 tokens', { exact: true })).toBeVisible();
    await expect(totals.getByText('Cost estimate unavailable.')).toBeVisible();
    await expect(section).toHaveCount(0);
    const menu = await openMenu(page, totals);
    const choice = menu.getByRole('menuitemcheckbox', { name: 'Context window' });
    const reset = menu.getByRole('menuitem', { name: 'Reset to default' });
    await expect(reset).toBeDisabled();
    await page.keyboard.press('End');
    await expect(choice).toBeFocused();
    await expect(choice).not.toBeChecked();
    await page.keyboard.press('Space');
    await expect(choice).toBeChecked();
    await expect(reset).toBeEnabled();
    await page.screenshot({ path: info.outputPath('context-choice.png'), animations: 'disabled' });
    await page.keyboard.press('Escape');
    await expect(menu).toBeHidden();
    const meter = section.getByRole('group', { name: 'Context: 25% used' });
    const tip = await readContext(page, meter, browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
    await page.screenshot({ path: info.outputPath('context-counts.png'), animations: 'disabled' });
    await page.keyboard.press('Escape');
    await expect(tip).toBeHidden();
    await expect(meter).toBeFocused();
    await expect(meter).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath('context-dismissed.png'), animations: 'disabled' });
    await openMenu(page, totals);
    await expect(choice).toBeChecked();
    await page.keyboard.press('End');
    await expect(reset).toBeFocused();
    await page.keyboard.press('Enter');
    await expect(menu).toBeHidden();
    await expect(section).toHaveCount(0);
    await expect(totals.getByText('76,500 tokens', { exact: true })).toBeVisible();
    expect(watch.pageErrors).toEqual([]);
  });
}
