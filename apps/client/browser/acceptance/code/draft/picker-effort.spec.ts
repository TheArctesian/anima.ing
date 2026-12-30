import { expect, test, type Locator } from '@playwright/test';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';

test.use({ userAgent: 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36' });

test.beforeEach(async ({ context }) => {
  const model = { value: 'sonnet', name: 'Sonnet 4.6', efforts: ['low', 'medium', 'high'], default_effort: 'medium' };
  await installDesktopShell(context, { ...EVERY_STATE, models: [{ program: 'claude_code', models: [model] }] });
  await (await installSyntheticHub(context)).signIn();
});

async function expectKeyboardRing(row: Locator) {
  await expect.poll(() => row.evaluate(node => {
    const probe = document.createElement('span');
    probe.hidden = true;
    probe.style.color = 'var(--focus-ring)';
    probe.style.outline = 'var(--border-focus) solid var(--focus-ring)';
    node.append(probe);
    const expected = getComputedStyle(probe);
    const actual = getComputedStyle(node);
    const result = {
      focused: document.activeElement === node,
      solid: actual.outlineStyle === 'solid',
      width: parseFloat(actual.outlineWidth) > 0 && actual.outlineWidth === expected.outlineWidth,
      color: actual.outlineColor === expected.color,
    };
    probe.remove();
    return result;
  })).toEqual({ focused: true, solid: true, width: true, color: true });
}

for (const theme of ['dark', 'light']) {
  test(`DS-10: change reasoning by keyboard and resume the Code draft in ${theme}`, async ({ page }, info) => {
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
    await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
    await page.goto(`${HUB_ORIGIN}/code`);
    const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
    await inbox.getByRole('button', { name: 'New thread' }).click();
    await page.mouse.move(1, 1);
    const message = page.getByRole('form', { name: 'Composer', exact: true }).getByRole('textbox');
    const dialog = page.getByRole('dialog', { name: 'Model', exact: true });
    const search = dialog.getByRole('combobox', { name: 'Search models' });
    const row = dialog.getByRole('option', { name: /Sonnet 4\.6/ });
    const group = dialog.getByRole('radiogroup', { name: 'Reasoning' });
    const medium = group.getByRole('radio', { name: /Medium.*Default/ });
    const high = group.getByRole('radio', { name: 'High', exact: true });
    await message.focus();
    await page.keyboard.type('Review.');
    await page.keyboard.press('ArrowLeft');
    await page.keyboard.press('Control+Shift+M');
    await expect(search).toBeFocused();
    await page.keyboard.type('Sonnet');
    await expect(row).toHaveAttribute('aria-selected', 'false');
    await page.keyboard.press('ArrowRight');
    await expect(row).toHaveAttribute('aria-selected', 'true');
    await expect(medium).toBeFocused();
    await expectKeyboardRing(medium);
    await expect(medium).toBeChecked();
    await expect(group).toBeInViewport({ ratio: 1 });
    await page.evaluate(() => document.fonts.ready);
    await page.screenshot({ path: info.outputPath('default.png'), animations: 'disabled', scale: 'css' });
    await page.keyboard.press('ArrowDown');
    await expect(high).toBeFocused();
    await expectKeyboardRing(high);
    await expect(medium).toBeChecked();
    await page.keyboard.press('Space');
    await expect(high).toBeChecked();
    await expect(medium).not.toBeChecked();
    await page.keyboard.press('ArrowLeft');
    await expect(search).toBeFocused();
    await expect(search).toHaveValue('Sonnet');
    await page.keyboard.press('Escape');
    await expect(message).toBeFocused();
    await expect(message).toHaveText('Review.');
    await page.keyboard.press('Control+Shift+M');
    await expect(search).toBeFocused();
    await expect(search).toHaveValue('');
    await expect(row).toHaveAttribute('aria-selected', 'true');
    await expect(high).toBeChecked();
    await expect(high).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath('reopened.png'), animations: 'disabled', scale: 'css' });
    await page.keyboard.press('Escape');
    await expect(dialog).toBeHidden();
    await expect(message).toBeFocused();
    await page.keyboard.type(' notes');
    await expect(message).toHaveText('Review notes.');
  });
}
