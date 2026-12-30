import { expect, test, type Locator, type Page } from '@playwright/test';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';

test.use({ userAgent: 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36' });

test.beforeEach(async ({ context }) => {
  const model = {
    value: 'atlas', name: 'Atlas', efforts: ['low', 'medium', 'high'], default_effort: 'medium',
    speeds: [{ id: 'fast', name: 'Fast' }],
  };
  await installDesktopShell(context, { ...EVERY_STATE, models: [{ program: 'codex', models: [model] }] });
  await (await installSyntheticHub(context)).signIn();
});

async function capture(page: Page, name: string) {
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function mark(chip: Locator) {
  const svg = chip.locator(':scope > svg.code-icon');
  await expect(svg).toHaveAttribute('aria-hidden', 'true');
  await expect(svg).toBeInViewport({ ratio: 1 });
  const path = svg.locator('path').first();
  await expect(path).toHaveAttribute('d', /.+/);
  return path.getAttribute('d');
}

async function focusRing(control: Locator) {
  await expect(control).toBeFocused();
  await expect(control).toHaveCSS('outline-style', 'solid');
  await expect(control).not.toHaveCSS('outline-width', '0px');
  await expect(control).toBeInViewport({ ratio: 1 });
}

async function supervise(dialog: Locator, tab: string) {
  const page = dialog.page();
  const trigger = dialog.getByRole('button', { name: /^Permissions:/ });
  await page.keyboard.press(tab);
  await expect(trigger).toHaveAccessibleName('Permissions: Full access');
  await focusRing(trigger);
  await page.keyboard.press('Enter');
  const group = dialog.getByRole('radiogroup', { name: 'Permissions' });
  const current = group.getByRole('radio', { name: 'Full access' });
  const supervised = group.getByRole('radio', { name: 'Supervised' });
  await expect(current).toBeFocused();
  await page.keyboard.press('Home');
  await expect(supervised).toBeFocused();
  await expect(supervised).toHaveAccessibleDescription('Ask before commands and file changes.');
  await expect(current).toBeChecked();
  await expect(supervised).not.toBeChecked();
  await expect(group).toBeInViewport({ ratio: 1 });
  await capture(page, 'supervised-preview');
  await page.keyboard.press('Space');
  await expect(group).toBeHidden();
  await expect(trigger).toHaveAccessibleName('Permissions: Supervised');
  await focusRing(trigger);
}

for (const theme of ['dark', 'light']) {
  test('DS-10: switch speed and keep supervised access on the unsent draft in ' + theme, async ({ page, browserName }) => {
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
    await page.emulateMedia({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference' });
    await page.goto(HUB_ORIGIN + '/code');
    const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
    await inbox.getByRole('button', { name: 'New thread' }).click();
    await page.mouse.move(1, 1);
    const form = page.getByRole('form', { name: 'Composer', exact: true });
    const message = form.getByRole('textbox');
    const previous = await mark(form.getByRole('button', { name: /^Claude Code default/ }));
    await message.focus();
    await page.keyboard.type('Review.');
    await page.keyboard.press('ArrowLeft');
    await capture(page, 'original');
    await page.keyboard.press('Control+Shift+M');
    const dialog = page.getByRole('dialog', { name: 'Model', exact: true });
    const search = dialog.getByRole('combobox', { name: 'Search models' });
    await expect(search).toBeFocused();
    await page.keyboard.type('Atlas');
    await expect(dialog.getByRole('option', { name: /Atlas/ })).toBeVisible();
    await page.keyboard.press('ArrowRight');
    await expect(dialog.getByRole('radio', { name: /^Medium/ })).toBeFocused();
    const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    const speed = dialog.getByRole('radiogroup', { name: 'Speed' });
    const standard = speed.getByRole('radio', { name: 'Standard' });
    const fast = speed.getByRole('radio', { name: 'Fast' });
    await page.keyboard.press(tab);
    await expect(standard).toBeFocused();
    await page.keyboard.press('ArrowRight');
    await focusRing(fast);
    await expect(standard).toBeChecked();
    await expect(fast).not.toBeChecked();
    await page.keyboard.press('Space');
    await expect(fast).toBeChecked();
    await expect(standard).not.toBeChecked();
    await expect(fast.locator('.bolt.fast svg')).toBeInViewport({ ratio: 1 });
    await capture(page, 'fast');
    await supervise(dialog, tab);
    await page.keyboard.press('Escape');
    await expect(dialog).toBeHidden();
    await expect(message).toBeFocused();
    const chip = form.getByRole('button', { name: /^Atlas,/ });
    await expect(chip).toHaveAccessibleName('Atlas, Medium Fast');
    expect(await mark(chip)).not.toBe(previous);
    await expect(chip.locator('.bolt.fast svg')).toBeInViewport({ ratio: 1 });
    await capture(page, 'fast-chip');
    await resetSpeed(dialog, chip);
    await expect(message).toBeFocused();
    await page.keyboard.type(' notes');
    await expect(message).toHaveText('Review notes.');
    await capture(page, 'standard-chip');
  });
}

async function resetSpeed(dialog: Locator, chip: Locator) {
  const page = dialog.page();
  await page.keyboard.press('Control+Shift+M');
  await expect(dialog.getByRole('combobox', { name: 'Search models' })).toBeFocused();
  const trigger = dialog.getByRole('button', { name: 'Permissions: Supervised' });
  const standard = dialog.getByRole('radio', { name: 'Standard' });
  const fast = dialog.getByRole('radio', { name: 'Fast' });
  await expect(fast).toBeChecked();
  await trigger.press('Enter');
  await expect(dialog.getByRole('radio', { name: 'Supervised', checked: true })).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(trigger).toBeFocused();
  await fast.press('Home');
  await focusRing(standard);
  await expect(fast).toBeChecked();
  await page.keyboard.press('Enter');
  await expect(standard).toBeChecked();
  await expect(fast).not.toBeChecked();
  await expect(trigger).toBeVisible();
  await capture(page, 'standard');
  await page.keyboard.press('Escape');
  await expect(dialog).toBeHidden();
  await expect(chip).toHaveAccessibleName('Atlas, Medium');
  await expect(chip.locator('.bolt')).toHaveCount(0);
}
