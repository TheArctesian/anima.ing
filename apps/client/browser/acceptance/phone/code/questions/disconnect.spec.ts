import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';
import { prompt, questions } from './question-hub';

test.use({ hasTouch: true, signedIn: true, reducedMotion: 'reduce', userAgent: IPHONE, viewport: { width: 320, height: 700 } });

test('DS-14: keep the inbox question readable offline and recheck the offer before sending', async ({ page, context, watch }, info) => {
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
  const state = await questions(page);
  await page.goto('/code');
  await expectPhoneFrame(page);
  const group = page.getByRole('list', { name: 'Needs you' });
  const review = group.getByRole('button', { name: /Review the latest/ });
  const compare = group.getByRole('button', { name: /Compare both versions/ });
  await expect(review).toBeEnabled();
  await expect(compare).toBeEnabled();
  await context.setOffline(true);
  try {
    await expect(review).toBeDisabled();
    await expect(compare).toBeDisabled();
    await expect(group.getByText(prompt.text)).toBeVisible();
    await expect(group.getByText('Reconnect to answer.')).toBeVisible();
    await page.screenshot({ path: info.outputPath('offline.png'), animations: 'disabled', scale: 'css' });
    state.changed = true;
  } finally {
    await context.setOffline(false);
  }
  await expect(group.getByText('Reconnect to answer.')).toHaveCount(0);
  await expect(review).toBeEnabled();
  await review.tap();
  await expect(group.getByText(/does not take an answer now/)).toBeVisible();
  expect(state.sent).toEqual([]);
  expect(watch.pageErrors).toEqual([]);
});
