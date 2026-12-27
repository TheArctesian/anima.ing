import type { Page } from '@playwright/test';
import { installDesktopShell } from '../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../gallery/threads/scenario';
import { expect, test } from '../test-hub';
import { HUB_ORIGIN } from '../synthetic/access';
import { installSyntheticHub } from '../synthetic/synthetic-hub';

const dialog = (page: Page) => page.getByRole('dialog', { name: 'Agent usage' });

// AU-14 / AIS-027 replaced the sidebar link, page heading and simultaneous tables with a named dialog and tabs.
// Old links supply the initial choices. Devices replaces the address, then the dialog retains changes in memory.
async function fromLink(page: Page, query = '') {
  await page.goto(`${HUB_ORIGIN}/agents/usage${query}`);
  await expect(page).toHaveURL(`${HUB_ORIGIN}/devices`);
  const usage = dialog(page);
  await expect(usage).toHaveAttribute('aria-modal', 'true');
  await expect(usage.getByRole('heading', { name: 'Agent usage', exact: true })).toBeVisible();
  return usage;
}

test.describe('split navigation', () => {
  test.use({ signedIn: true });

  test('AU-14: selecting a split reveals its first result while keeping the tab in view', async ({ page }) => {
    await page.setViewportSize({ width: 800, height: 900 });
    const usage = await fromLink(page);
    await expect(usage.locator('.glass-layer')).toHaveCSS('backdrop-filter', 'none');
    const device = usage.getByRole('tab', { name: /^Device/ });
    await device.click();
    const first = usage.getByRole('tabpanel').getByRole('rowheader').first();
    await expect(first).toBeInViewport({ ratio: 1 });
    await expect(device).toBeInViewport({ ratio: 1 });
    await expect(page.locator('[data-row-sessions]')).toHaveCount(0);
    await first.hover();
    await expect(page.locator('[data-row-sessions]')).toBeVisible();
    await page.keyboard.press('Escape');
    await page.setViewportSize({ width: 800, height: 520 });
    await device.focus();
    await device.press('ArrowRight');
    const repository = usage.getByRole('tab', { name: /^Repository/ });
    await expect(repository).toBeFocused();
    await expect(device).toHaveAttribute('aria-selected', 'true');
    await repository.press('Enter');
    await expect(repository).toHaveAttribute('aria-selected', 'true');
    await expect(repository).toBeFocused();
    await expect(repository).toBeInViewport({ ratio: 1 });
    await expect(first).toBeInViewport({ ratio: 1 });
  });
});

test.describe('signed in', () => {
  test.use({ signedIn: true });

  test('AIS-020, AU-14: the dialog shows totals, days, accounts and each split over Devices', async ({ page, watch, hub }) => {
    const usage = await fromLink(page);
    await expect(usage.getByRole('region', { name: 'Totals' })).toContainText('not a bill');
    const viewport = page.viewportSize();
    if (!viewport) throw new Error('A desktop viewport is required');
    await expect.poll(async () => {
      const box = await usage.boundingBox();
      return box && [Math.round(100 * box.width / viewport.width), Math.round(100 * box.height / viewport.height)];
    }).toEqual([90, 90]);
    await expect(usage.getByRole('list', { name: 'Estimated cost for each day (UTC)' }).getByRole('listitem')).toHaveCount(30);
    await expect(usage.getByRole('table', { name: 'By model' })).toContainText('No price');
    const reads = () => hub.recording.where({ channel: 'graphql', operation: 'AgentUsage' }).length;
    const previous = reads();
    await usage.getByRole('button', { name: 'Refresh', exact: true }).click();
    await expect.poll(reads).toBeGreaterThan(previous);
    await expect(usage.getByRole('listitem', { name: /Codex account/ }).getByRole('meter').first()).toBeVisible();
    await usage.getByRole('tab', { name: /^Device/ }).click();
    const devices = usage.getByRole('table', { name: 'By device' });
    await expect(devices).toContainText('mac-mini');
    await expect(devices).toContainText("Runs as a system unit: it cannot see a user's sessions");
    await expect(devices).toContainText("Turned off in the daemon's settings");
    await usage.getByRole('tab', { name: /^Repository/ }).click();
    await expect(usage.getByRole('table', { name: 'By repository' })).toContainText('example/anima');
    await usage.getByRole('button', { name: 'Close', exact: true }).click();
    await expect(usage).toHaveCount(0);
    await expect(page.getByRole('heading', { name: 'Devices', level: 1 })).toBeVisible();
    await expect(page.getByRole('navigation', { name: 'Main' }).getByRole('link', { name: 'Agent usage' })).toHaveCount(0);
    expect(watch.pageErrors).toEqual([]);
  });

  test('AIS-027: a saved address restores filters and changes update the chart in place', async ({ page }) => {
    const usage = await fromLink(page, '?days=90&count=sessions&source=CODEX');
    await expect(usage.getByRole('radio', { name: '90 days' })).toBeChecked();
    await expect(usage.getByRole('radio', { name: 'Sessions' })).toBeChecked();
    const days = usage.getByRole('list', { name: 'Sessions for each day (UTC)' }).getByRole('listitem');
    await expect(days).toHaveCount(90);
    const models = usage.getByRole('table', { name: 'By model' });
    await expect(models).toContainText('gpt-5-codex');
    await expect(models).not.toContainText('claude-opus-4');
    await usage.getByRole('radio', { name: '7 days' }).click();
    await expect(days).toHaveCount(7);
    await expect(page).toHaveURL(`${HUB_ORIGIN}/devices`);
  });
});

test.describe('AU-14 interactions', () => {
  test.use({ signedIn: true });

  test('AU-14: Limits and Open usage share choices and restore focus after dismissal', async ({ context, page }) => {
    await installDesktopShell(context, EVERY_STATE);
    await page.goto(`${HUB_ORIGIN}/code`);
    const limits = page.getByRole('button', { name: /^Limits:/ });
    await expect(limits).toBeVisible();
    await limits.click();
    await page.getByRole('region', { name: 'Limits' }).getByRole('button', { name: 'Agent usage' }).click();
    const usage = dialog(page);
    await usage.getByRole('radio', { name: '7 days' }).click();
    await page.keyboard.press('Escape');
    await expect(usage).toHaveCount(0);
    await expect(limits).toBeFocused();
    const shortcut = await page.evaluate(() => /Macintosh|Mac OS X/.test(navigator.userAgent) ? 'Meta+k' : 'Control+k');
    await page.keyboard.press(shortcut);
    const palette = page.getByRole('dialog', { name: 'Command palette' });
    await expect(palette).toBeVisible();
    await palette.getByRole('option', { name: /Open usage/ }).click();
    await expect(usage.getByRole('radio', { name: '7 days' })).toBeChecked();
    await expect(page).toHaveURL(`${HUB_ORIGIN}/code`);
    await page.mouse.click(2, 2);
    await expect(usage).toHaveCount(0);
  });

  test('AIS-025, AIS-027: Escape dismisses the hovered sessions tip before the modal', async ({ page, watch }) => {
    const usage = await fromLink(page);
    const model = usage.getByRole('button', { name: 'Codex gpt-5-codex' });
    const tip = page.getByRole('status', { name: 'Sessions of Codex gpt-5-codex' });
    await model.hover();
    await expect(tip).toContainText('example/anima');
    await expect(tip).toContainText('Codex on mac-mini');
    await expect(tip).toContainText('prompts');
    await expect(tip).toContainText('tokens');
    await expect(tip).toContainText('$');
    // Dismiss once after the animation settles, then again as soon as keyboard focus opens it.
    await tip.evaluate(async el => {
      await new Promise(resolve => requestAnimationFrame(resolve));
      await Promise.all(el.getAnimations().map(animation => animation.finished));
    });
    await page.screenshot({ path: test.info().outputPath('sessions-open.png'), scale: 'css' });
    const label = await model.boundingBox();
    const popup = await tip.boundingBox();
    expect(label).not.toBeNull();
    expect(popup?.x).toBeGreaterThanOrEqual((label?.x ?? 0) + (label?.width ?? 0));
    await page.keyboard.press('Escape');
    // A layout change can arrive while the closing panel still listens for a resize.
    await page.evaluate(() => window.dispatchEvent(new Event('resize')));
    await expect(tip).toHaveCount(0);
    await expect(usage).toBeVisible();
    await page.screenshot({ path: test.info().outputPath('sessions-closed.png'), scale: 'css' });
    await model.focus();
    await page.keyboard.press('Tab');
    await expect(tip).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(tip).toHaveCount(0);
    await expect(usage).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(usage).toHaveCount(0);
    expect(watch.pageErrors).toEqual([]);
  });
});

test.describe('AU-14 split choices', () => {
  test.use({ signedIn: true });

  test('AIS-027: a repository limits the models and the repository split stays whole', async ({ page, hub }) => {
    const usage = await fromLink(page);
    const tab = usage.getByRole('tab', { name: /^Repository/ });
    await tab.click();
    const repositories = usage.getByRole('table', { name: 'By repository' });
    const site = repositories.getByRole('rowheader').getByRole('button', { name: 'example/site' });
    await site.click();
    await expect(site).toHaveAttribute('aria-pressed', 'true');
    await expect.poll(() => hub.recording.where({ operation: 'AgentUsage' }).at(-1)?.variables)
      .toMatchObject({ filter: { repository: 'github.com/example/site' } });
    await expect(page).toHaveURL(`${HUB_ORIGIN}/devices`);
    await usage.getByRole('tab', { name: /^Model/ }).press('Enter');
    const models = usage.getByRole('table', { name: 'By model' });
    await expect(models).toContainText('claude-sonnet-4');
    await expect(models).not.toContainText('claude-opus-4');
    await tab.click();
    await expect(repositories).toContainText('example/anima');
    await repositories.getByRole('rowheader').getByRole('button', { name: 'All repositories' }).click();
    await usage.getByRole('tab', { name: /^Model/ }).press('Enter');
    await expect(models).toContainText('claude-opus-4');
  });

  test('AIS-027: model and device rows select the chart and the device filter', async ({ page }) => {
    const usage = await fromLink(page, '?repository=github.com%2Fexample%2Fanima');
    const models = usage.getByRole('table', { name: 'By model' });
    await expect(models).toContainText('gpt-5-codex');
    await expect(models).not.toContainText('claude-sonnet-4');
    const model = models.getByRole('button', { name: 'Codex gpt-5-codex' });
    await model.click();
    await expect(model).toHaveAttribute('aria-pressed', 'true');
    await expect(usage.getByRole('list', { name: /Codex gpt-5-codex only/ })).toBeVisible();
    await model.click();
    await expect(model).toHaveAttribute('aria-pressed', 'false');
    await usage.getByRole('tab', { name: /^Device/ }).press('Enter');
    const devices = usage.getByRole('table', { name: 'By device' });
    const mac = devices.getByRole('button', { name: 'mac-mini', exact: true });
    await devices.getByRole('button', { name: 'nas', exact: true }).hover();
    await expect(page.getByRole('status', { name: 'Sessions of nas' })).toBeVisible();
    await mac.click();
    await expect(usage.getByRole('button', { name: 'Device: mac-mini' })).toBeVisible();
    await mac.click();
    await expect(usage.getByRole('button', { name: 'Device: All devices' })).toBeVisible();
  });
});

test.describe('AU-14 phone', () => {
  test.use({ signedIn: true, hasTouch: true, viewport: { width: 390, height: 844 } });

  test('AU-14: tapping Device reveals the first result with reduced motion', async ({ page }) => {
    await page.emulateMedia({ reducedMotion: 'reduce' });
    const usage = await fromLink(page);
    await expect(usage.locator('.glass-layer')).toHaveCSS('backdrop-filter', 'none');
    const device = usage.getByRole('tab', { name: /^Device/ });
    await device.tap();
    await expect(device).toHaveAttribute('aria-selected', 'true');
    await expect(device).toBeInViewport({ ratio: 1 });
    await expect(usage.getByRole('table', { name: 'By device' }).getByRole('rowheader').first()).toBeInViewport({ ratio: 1 });
    const choices = usage.getByRole('radiogroup');
    await expect(choices).toHaveCount(2);
    for (const group of await choices.all()) {
      await expect(group).toBeInViewport({ ratio: 1 });
      expect(await group.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
    }
    await page.screenshot({ path: test.info().outputPath('device-split.png'), scale: 'css' });
  });

  test('AIS-027: the dialog fills a phone and tapping a session count shows its sessions', async ({ page }) => {
    const usage = await fromLink(page);
    await expect.poll(() => usage.boundingBox()).toMatchObject({ x: 0, y: 0, width: 390, height: 844 });
    const row = usage.getByRole('row').filter({ hasText: 'gpt-5-codex' });
    const count = row.getByRole('button', { name: /show the sessions of Codex/ });
    await count.tap();
    const tip = page.getByRole('status', { name: 'Sessions of Codex gpt-5-codex' });
    await expect(tip).toContainText('example/anima');
    await page.keyboard.press('Escape');
    await expect(tip).toHaveCount(0);
    await expect(usage).toBeVisible();
  });
});

test('AIS-020: with no device the dialog is an empty state that leads to the Devices page', async ({ browser }) => {
  const context = await browser.newContext();
  const hub = await installSyntheticHub(context, { fixtures: (loaded) => ({ ...loaded, devices: [] }) });
  await hub.signIn();
  const page = await context.newPage();
  const usage = await fromLink(page);
  await expect(usage.getByText('No use counts yet')).toBeVisible();
  await expect(usage.getByText('To install it, open a device, then Settings, then Daemon.')).toBeVisible();
  await expect(usage.getByRole('link', { name: 'Open Devices' })).toBeVisible();
  await context.close();
});
