import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

for (const [width, label, prefix] of [
  [320, 'Write', 'Help me write '],
  [390, 'Plan', 'Make a step-by-step plan for '],
  [1280, 'Explore', 'Give me a few ideas for '],
] as const) {
  test(`DS-10: start an editable Chat draft with ${label} at ${width}px`, async ({ page, context, watch }, info) => {
    const plainChat = { model: 'local-model', prompt: prefix + 'a trip', reply: 'Ready.' };
    await page.setViewportSize({ width, height: 800 });
    await installDesktopShell(context, { ...EVERY_STATE, plainChat });
    await page.goto('/code');
    await page.getByRole('button', { name: 'Chat mode', exact: true }).tap();
    const group = page.getByRole('group', { name: 'Start a draft' });
    const message = page.getByRole('textbox', { name: 'Message' });
    const choice = group.getByRole('button', { name: label });
    await expect(choice).toBeVisible();
    await page.evaluate(() => document.fonts.ready);
    for (const button of await group.getByRole('button').all()) {
      await expect(button).toBeInViewport({ ratio: 1 });
      expect((await button.boundingBox())?.height).toBeGreaterThanOrEqual(44);
    }
    await page.screenshot({ path: info.outputPath('choices.png'), scale: 'css' });
    if (width === 1280) {
      await choice.focus();
      await page.keyboard.press('Enter');
    } else await choice.tap();
    await expect(message).toBeFocused();
    await expect(group).toBeHidden();
    await page.keyboard.type('a trip');
    await expect(message).toHaveText(plainChat.prompt);
    await expect(page.getByRole('article')).toHaveCount(0);
    await page.screenshot({ path: info.outputPath('draft.png'), scale: 'css' });
    await message.fill('');
    await expect(group).toBeVisible();
    await page.setViewportSize({ width, height: 300 });
    await expect(group).toBeHidden();
    await expect(message).toBeInViewport({ ratio: 1 });
    expect(watch.pageErrors).toEqual([]);
  });
}
