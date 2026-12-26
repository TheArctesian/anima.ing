import { expect, test } from '../../../test-hub';
import { onOperations } from '../../../gallery/steps';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const accounts = [
  { key: 'a'.repeat(64), shortKey: 'aaaaaaaa', source: 'CODEX', plan: 'Pro', usedPercent: 35 },
  { key: 'b'.repeat(64), shortKey: 'bbbbbbbb', source: 'CLAUDE_CODE', plan: null, usedPercent: 82 },
].map(({ usedPercent, ...account }) => ({
  ...account, reportedAt: new Date().toISOString(), profile: null, devices: [],
  limits: [{ window: 'seven_day', usedPercent, resetsAt: null, reached: false }],
}));

for (const [width, theme] of [[1280, 'dark'], [1280, 'light'], [960, 'light']] as const) {
  test.describe(`TH180: ${width}px ${theme} desktop`, () => {
    test.beforeEach(async ({ page }) => {
      await page.setViewportSize({ width, height: 820 });
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    });

    test('open the nearest account, dismiss limits and return from Agent usage', async ({ page, context, watch }, info) => {
      await installDesktopShell(context, EVERY_STATE);
      await onOperations(page, ['CodeLimits'], route => route.fulfill({ json: { data: { agentUsage: { accounts } } } }));
      await page.goto('/code');
      const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
      const limits = inbox.getByRole('button', { name: /^Limits:.*82 %/ });
      await expect(inbox.getByRole('button', { name: 'Archived (2)' })).toBeVisible();
      await expect(limits).toBeInViewport({ ratio: 1 });
      await limits.press('Enter');
      const panel = page.getByRole('region', { name: 'Limits', exact: true });
      const usage = panel.getByRole('button', { name: 'Agent usage' });
      await expect(panel.getByRole('listitem', { name: /aaaaaaaa/ })).toContainText('Pro');
      const other = panel.getByRole('listitem', { name: /bbbbbbbb/ });
      await expect(other).toBeVisible();
      await expect(other).not.toContainText(/Pro|null|undefined/);
      await expect(other.getByRole('meter')).toHaveAttribute('aria-valuenow', '82');
      await expect(panel).toHaveCSS('opacity', '1');
      await expect(panel).toBeInViewport({ ratio: 1 });
      await page.screenshot({ path: info.outputPath('accounts.png'), scale: 'css' });
      await usage.press('Escape');
      await expect(panel).toBeHidden();
      await expect(limits).toBeFocused();
      await limits.click();
      await expect(panel).toBeVisible();
      await page.getByRole('heading', { name: 'No thread is open' }).click();
      await expect(panel).toBeHidden();
      await limits.press('Enter');
      await usage.press('Enter');
      const dialog = page.getByRole('dialog', { name: 'Agent usage' });
      await expect(dialog).toBeVisible();
      await page.keyboard.press('Escape');
      await expect(dialog).toBeHidden();
      await expect(limits).toBeFocused();
      expect(watch.pageErrors).toEqual([]);
    });

    test('keep Settings reachable when no archived threads or limits exist', async ({ page, context, watch }) => {
      await installDesktopShell(context, { ...EVERY_STATE, listings: [] });
      await onOperations(page, ['CodeLimits'], route => route.fulfill({ json: { data: { agentUsage: { accounts: [] } } } }));
      const read = page.waitForResponse(response => response.request().postData()?.includes('query CodeLimits') === true);
      await page.goto('/code');
      await read;
      const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
      await expect(inbox.getByRole('button', { name: 'New thread' })).toBeVisible();
      await expect(inbox.getByRole('button', { name: /^Archived/ })).toHaveCount(0);
      await expect(inbox.getByRole('button', { name: /^Limits:/ })).toHaveCount(0);
      await inbox.getByRole('button', { name: 'Settings', exact: true }).press('Enter');
      await expect(page).toHaveURL(/\/settings/);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
