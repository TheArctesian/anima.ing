import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';
import { HUB_ORIGIN } from '../../../../synthetic/access';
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

for (const lost of [false, true]) {
  test('DS-14: reconnect to the original ' + (lost ? 'unconfirmed' : 'delivered') + ' inbox answer without resending', async ({ page, context, watch }, info) => {
    await installDesktopShell(context, EVERY_STATE);
    await installCodeAnswers(context);
    const state = await questions(page);
    const commands: string[] = [];
    await page.route(HUB_ORIGIN + '/graphql', async route => {
      const { query, variables } = route.request().postDataJSON() as { query: string; variables: { input: { command: string } } };
      if (query.includes('MobileRemoteAnswer')) commands.push(variables.input.command);
      if (lost && !state.confirmed && (query.includes('MobileRemoteAnswer') || query.includes('MobileRemoteCommand'))) {
        return route.fulfill({ json: { errors: [{ message: 'Missing receipt', extensions: { code: 'INTERNAL' } }] } });
      }
      await route.fallback();
    });
    await page.goto('/code');
    const group = page.getByRole('list', { name: 'Needs you' });
    const choice = group.getByRole('button', { name: /Review the latest/ });
    const check = group.getByRole('button', { name: 'Check answer status' });
    const retry = group.getByRole('button', { name: 'Retry same answer' });
    await choice.tap();
    await expect(check).toBeEnabled();
    if (lost) await expect(retry).toBeEnabled();
    await context.setOffline(true);
    try {
      await expect(choice).toBeDisabled();
      await expect(check).toBeDisabled();
      if (lost) await expect(retry).toBeDisabled();
      await expect(group.getByText('Reconnect to check your answer.')).toBeVisible();
      await page.screenshot({ path: info.outputPath('pending.png'), animations: 'disabled', scale: 'css' });
      state.confirmed = true;
    } finally {
      await context.setOffline(false);
    }
    await expect(group).toHaveCount(0);
    await expect(page.getByRole('link', { name: /Review checkout/ })).toContainText('Done');
    expect(commands).toHaveLength(1);
    expect(state.checked).toContain(commands[0]);
    expect(watch.pageErrors).toEqual([]);
  });
}
