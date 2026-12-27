import { expect, test } from '../../test-hub';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';

test.use({ signedIn: true, hasTouch: true });

for (const height of [800, 520]) {
  test(`DS-10: keep the Chat model trigger reachable at 1280×${height}`, async ({ page, context, watch }, info) => {
    const plainChat = { model: 'local-model-with-a-long-display-name', cloud: ['@claude/opus'], prompt: 'Keep this draft', reply: 'Unused' };
    await page.setViewportSize({ width: 1280, height });
    await installDesktopShell(context, { ...EVERY_STATE, plainChat });
    await page.emulateMedia({ colorScheme: 'dark', reducedMotion: 'reduce' });
    await page.goto('/code');
    await page.getByRole('button', { name: 'Chat mode', exact: true }).tap();
    const message = page.getByRole('textbox', { name: 'Message', exact: true });
    const trigger = page.getByRole('button', { name: 'Model, ' + plainChat.model, exact: true });
    const picker = page.getByRole('dialog', { name: 'Model', exact: true });
    await expect(trigger).toBeVisible();
    await page.evaluate(() => document.fonts.ready);
    await message.fill(plainChat.prompt);
    await trigger.tap();
    await expect(picker).toHaveCSS('opacity', '1');
    await expect(picker.getByRole('option', { name: /local-model/ })).toBeVisible();
    await page.screenshot({ path: info.outputPath('anchored.png'), animations: 'disabled', scale: 'css' });
    const controls = page.getByRole('group', { name: 'Window', exact: true });
    const frameless = await page.locator('html').getAttribute('data-titlebar') === 'frameless';
    if (frameless) await expect(controls).toBeVisible();
    const strip = await controls.isVisible() ? await controls.boundingBox() : null;
    const chip = await trigger.boundingBox();
    const panel = await picker.boundingBox();
    if (!panel || !chip) throw new Error('Missing model picker or trigger');
    const lane = await page.getByRole('region', { name: 'Conversation', exact: true }).boundingBox();
    if (!lane) throw new Error('Missing Chat pane');
    expect(panel.x).toBeGreaterThanOrEqual(lane.x);
    expect(panel.x + panel.width).toBeLessThanOrEqual(lane.x + lane.width);
    expect(Math.abs(panel.x - chip.x)).toBeLessThan(2);
    if (strip) expect(panel.y).toBeGreaterThanOrEqual(strip.y + strip.height);
    expect(panel.y + panel.height <= chip.y || panel.y >= chip.y + chip.height).toBe(true);
    await expect(picker).toBeInViewport({ ratio: 1 });
    await trigger.tap();
    await expect(picker).toBeHidden();
    await trigger.tap();
    await picker.getByRole('combobox', { name: 'Search models' }).fill('opus');
    const cloud = picker.getByRole('option', { name: /Claude Opus/ });
    await expect(cloud).toBeInViewport({ ratio: 1 });
    await cloud.tap();
    await expect(trigger).toBeHidden();
    await expect(page.getByRole('button', { name: /^Model, Claude Opus/ })).toBeVisible();
    await expect(message).toHaveText(plainChat.prompt);
    expect(watch.pageErrors).toEqual([]);
  });
}
