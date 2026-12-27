import { expect, test } from '../../test-hub';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

test('DS-10: keep a Chat draft and its controls reachable when the phone keyboard reduces the viewport', async ({ page, context, watch }, info) => {
  const plainChat = { model: 'local-model', prompt: 'Review the notes', reply: 'Ready.' };
  const full = { width: 390, height: 800 };
  await page.setViewportSize(full);
  await installDesktopShell(context, { ...EVERY_STATE, plainChat });
  await page.goto('/code');
  await page.getByRole('button', { name: 'Chat mode', exact: true }).tap();
  const form = page.getByRole('form', { name: 'Chat composer' });
  const heading = form.getByRole('heading', { name: 'What can I help with?' });
  const message = form.getByRole('textbox', { name: 'Message' });
  await expect(heading).toBeInViewport({ ratio: 1 });
  await message.fill('Review');
  await page.setViewportSize({ ...full, height: 390 });
  await expect(heading).toBeHidden();
  await expect(message).toBeFocused();
  await page.keyboard.type(' the notes');
  await expect(message).toHaveText(plainChat.prompt);
  await expect(message).toBeInViewport({ ratio: 1 });
  const controls = form.getByRole('button');
  await expect(controls).toHaveCount(4);
  for (const button of await controls.all()) await expect(button).toBeInViewport({ ratio: 1 });
  await page.screenshot({ path: info.outputPath('keyboard.png'), scale: 'css', animations: 'disabled' });
  await page.setViewportSize(full);
  await expect(heading).toBeInViewport({ ratio: 1 });
  await expect(message).toHaveText(plainChat.prompt);
  await form.getByRole('button', { name: 'Send', exact: true }).tap();
  await expect(page.getByRole('article', { name: 'Reply from local-model' })).toContainText(plainChat.reply);
  expect(watch.pageErrors).toEqual([]);
});
