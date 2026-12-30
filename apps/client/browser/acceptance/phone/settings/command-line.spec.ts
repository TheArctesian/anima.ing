import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../gallery/code-phone/phone-frame';
import { onOperations } from '../../../gallery/steps';

async function syntheticAccess(page: Page) {
  const session = {
    id: 'desk', computer: 'Desk', linked: false, current: false, createdAt: '2026-01-01T12:00:00Z',
    lastUsedAt: null, expiresAt: null,
  };
  const codes: string[] = [];
  let writes = 0;
  await onOperations(page, ['CommandLineSessions'], route =>
    route.fulfill({ json: { data: { commandLineSessions: [session] } } }));
  await onOperations(page, ['CommandLineSignInDetails'], async route => {
    const body = route.request().postDataJSON() as { variables: { userCode: string } };
    codes.push(body.variables.userCode);
    await route.fulfill({ json: { data: { commandLineSignIn: null } } });
  });
  await onOperations(page, ['ApproveCommandLineSignIn', 'RevokeCommandLineSession'], async route => {
    writes++;
    await route.abort();
  });
  return { codes, writes: () => writes };
}

async function exposed(item: Locator) {
  await expect(item).toBeInViewport({ ratio: 1 });
  await expect.poll(() => item.evaluate(node => {
    const box = node.getBoundingClientRect();
    const x = box.left + box.width / 2;
    return [box.top + 2, box.bottom - 2].every(y => node.contains(document.elementFromPoint(x, y)));
  })).toBe(true);
}

async function center(item: Locator) {
  await item.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await exposed(item);
}

async function capture(page: Page, name: string) {
  await expectPhoneFrame(page);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function ring(item: Locator) {
  await expect(item).toBeFocused();
  await expect.poll(() => item.evaluate(node => {
    const style = getComputedStyle(node);
    const margin = parseFloat(style.outlineWidth) + parseFloat(style.outlineOffset);
    const box = node.getBoundingClientRect();
    return style.outlineStyle === 'solid' && parseFloat(style.outlineWidth) >= 2 &&
      box.left >= margin && box.top >= margin && box.right + margin <= innerWidth && box.bottom + margin <= innerHeight;
  })).toBe(true);
}

async function expiredCode(page: Page) {
  const approval = page.getByRole('region', { name: 'Approve a sign-in' });
  const input = approval.getByRole('textbox', { name: 'Code shown in the terminal' });
  const check = approval.getByRole('button', { name: 'Continue' });
  await exposed(input);
  await input.tap();
  await input.fill('BCDF');
  await expect(check).toBeDisabled();
  await input.fill('BCDF-GHJK');
  await expect(check).toBeEnabled();
  await input.press('Enter');
  const status = approval.getByRole('status');
  await expect(status).toHaveText('This code is incorrect or has expired. Check the terminal and try again.');
  await expect(input).toHaveValue('BCDF-GHJK');
  await expect(approval.getByRole('button', { name: 'Approve', exact: true })).toHaveCount(0);
  await exposed(status);
  await expect(input).toBeEditable();
  await ring(input);
  await capture(page, 'expired');
}

async function keepSession(page: Page) {
  const sessions = page.getByRole('region', { name: 'Signed-in command lines' });
  const row = sessions.getByRole('listitem');
  await expect(row).toContainText('Remote, no expiry');
  await expect(row).toContainText('Last used never');
  const revoke = row.getByRole('button', { name: 'Revoke Desk' });
  await center(revoke);
  const tab = test.info().project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
  await sessions.getByRole('button', { name: 'Refresh' }).press(tab);
  await ring(revoke);
  await page.keyboard.press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Revoke command-line access?' });
  await expect(dialog).toHaveAccessibleDescription(/Desk will need to sign in again.*hosted applications will keep running/);
  const cancel = dialog.getByRole('button', { name: 'Cancel' });
  await expect.poll(() => dialog.evaluate(node => node.contains(document.activeElement))).toBe(true);
  await expect(dialog.getByRole('button', { name: 'Revoke' })).not.toBeFocused();
  await expect(dialog).toHaveCSS('opacity', '1');
  const backing = dialog.locator(':scope > .glass-layer[data-solid]');
  await expect(backing).toHaveCSS('opacity', '1');
  await expect(backing).toHaveCSS('background-color', /^rgb\(\d+, \d+, \d+\)$/);
  await ring(cancel);
  await exposed(cancel);
  await exposed(dialog.getByRole('button', { name: 'Revoke' }));
  await capture(page, 'confirm');
  await page.keyboard.press('Escape');
  await expect(dialog).toHaveCount(0);
  await ring(revoke);
  await exposed(revoke);
  await capture(page, 'retained');

  await revoke.tap();
  await expect(cancel).toBeFocused();
  await expect(cancel).not.toHaveAttribute('data-confirm-keyboard');
  await cancel.tap();
  await expect(dialog).toHaveCount(0);
  await expect(revoke).not.toHaveAttribute('data-confirm-keyboard');
}

for (const [width, height, theme, userAgent] of [[320, 740, 'dark', ANDROID], [390, 844, 'light', IPHONE]] as const) {
  test.describe('Phone command-line access at ' + String(width) + 'px', () => {
    test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', userAgent, viewport: { width, height } });

    test('reject an expired code and escape revocation without changing access', async ({ page, hub, watch }) => {
      const access = await syntheticAccess(page);
      await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
      await page.goto('/device');
      await expect(page.getByRole('heading', { level: 1, name: 'Command line', exact: true })).toBeVisible();
      await expect(page).toHaveTitle('Command line – Anima.ing');
      await expect(page.getByRole('button', { name: 'Revoke Desk' })).toBeVisible();
      await expiredCode(page);
      await keepSession(page);
      const back = page.locator('.command-line').getByRole('link', { name: 'Settings' });
      await center(back);
      await back.tap();
      await expect(page).toHaveURL(/\/settings(?:[?#]|$)/);
      await expect(page.getByRole('heading', { level: 1, name: 'Settings', exact: true })).toBeVisible();
      await expect(page).toHaveTitle('Settings – Anima.ing');
      await capture(page, 'settings-return');
      expect(access.codes).toEqual(['BCDF-GHJK']);
      expect(access.writes()).toBe(0);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
