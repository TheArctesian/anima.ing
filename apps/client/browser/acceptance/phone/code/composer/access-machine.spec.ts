import { expect, test } from '../../../../test-hub';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';

test.use({ signedIn: true, hasTouch: true, userAgent: IPHONE, reducedMotion: 'reduce', viewport: { width: 320, height: 844 } });

test('Wrap a long computer name above requested access at double text', async ({ page, context, watch }, info) => {
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context, true);
  await page.goto('/code?new');
  await page.evaluate(async () => {
    document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  });
  await page.getByRole('button', { name: 'Choose project' }).tap();
  const dialog = page.getByRole('dialog', { name: 'Project & agent' });
  const machine = 'LongComputerNameWithoutSpacesForLayoutTesting';
  const group = dialog.getByRole('group', { name: machine });
  await group.getByRole('button', { name: /Users\/you\/anima Claude Code/i }).tap();
  const access = dialog.getByRole('combobox', { name: 'Requested access', exact: true });
  const done = dialog.getByRole('button', { name: 'Done', exact: true });
  await expect(access).toHaveAccessibleDescription(machine);
  const caption = dialog.locator('[id="' + String(await access.getAttribute('aria-describedby')) + '"]');
  await page.screenshot({ path: info.outputPath('access.png'), scale: 'css', animations: 'disabled' });
  await expect(caption).toHaveText(machine);
  await expect(caption).toBeInViewport({ ratio: 1 });
  expect(await caption.evaluate(node => node.scrollHeight <= node.clientHeight + 1 &&
    node.clientHeight > parseFloat(getComputedStyle(node).lineHeight))).toBe(true);
  for (const element of [caption, access, dialog.locator('.body'), dialog]) {
    expect(await element.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
  }
  await expect(access).toBeInViewport({ ratio: 1 });
  await expect(access).toHaveValue('');
  await expect(done).toBeDisabled();
  await access.tap({ trial: true });
  await access.selectOption('ask');
  await expect(done).toBeEnabled();
  await expect(done).toBeInViewport({ ratio: 1 });
  await done.tap();
  await expect(dialog).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Project and access' })).toHaveAccessibleDescription(machine);
  await expect(page.getByText('Supervised', { exact: true })).toBeVisible();
  await expectPhoneFrame(page);
  expect(watch.pageErrors).toEqual([]);
});
