import { followUps } from '../follow-up-actions';
import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';

test.use({
  hasTouch: true, signedIn: true, reducedMotion: 'reduce',
  userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
});

test('DS-14: removing follow-up files by keyboard returns to the draft caret without opening it on touch', async ({ page, context, watch }) => {
  await page.setViewportSize({ width: 320, height: 700 });
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
  const state = await followUps(page);
  await page.goto('/code?thread=attention');
  const actions = page.getByRole('region', { name: 'Thread actions' });
  const input = actions.getByRole('textbox', { name: 'Follow-up' });
  const attach = actions.getByRole('button', { name: 'Add attachment' });
  const picker = actions.locator('input[type=file]:not([accept])');
  const first = actions.getByRole('button', { name: 'Remove first.txt' });
  const second = actions.getByRole('button', { name: 'Remove second.txt' });
  const file = { name: 'first.txt', mimeType: 'text/plain', buffer: Buffer.from('Review') };
  await input.fill('Review.');
  await input.press('ArrowLeft');
  await attach.press('Enter');
  await picker.setInputFiles([file, { ...file, name: 'second.txt' }]);
  await second.press('Space');
  await expect(second).toHaveCount(0);
  await expect(first).toBeFocused();
  await expect(first).toBeInViewport({ ratio: 0.99 });
  await page.keyboard.press('Enter');
  await expect(first).toHaveCount(0);
  await expect(input).toBeFocused();
  await page.keyboard.type(' notes');
  await expect(input).toHaveValue('Review notes.');
  await attach.tap();
  await picker.setInputFiles(file);
  await first.tap();
  await expect(first).toHaveCount(0);
  await expect(input).not.toBeFocused();
  await expect(input).toHaveValue('Review notes.');
  expect(state.sent).toEqual([]);
  expect(watch.pageErrors).toEqual([]);
});
