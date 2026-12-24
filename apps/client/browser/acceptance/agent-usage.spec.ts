import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../test-hub';
import { HUB_ORIGIN } from '../synthetic/access';
import { installSyntheticHub } from '../synthetic/synthetic-hub';

/** Agent usage is a dialog (AU-14): the address of its old page opens it over Devices. */
async function openUsage(page: Page, query = ''): Promise<Locator> {
  await page.goto(`${HUB_ORIGIN}/agents/usage${query}`);
  const dialog = page.getByRole('dialog', { name: 'Agent usage' });
  await expect(dialog).toBeVisible();
  await expect(page).toHaveURL(`${HUB_ORIGIN}/devices`);
  return dialog;
}

test.describe('signed in', () => {
  test.use({ signedIn: true });

  test('AIS-020: the dialog shows the totals, the days, and the use by model, by device and by repository', async ({ page, watch }) => {
    const dialog = await openUsage(page);
    await expect(dialog.getByRole('region', { name: 'Totals' })).toContainText('not a bill');
    await expect(dialog.getByRole('list', { name: 'Estimated cost for each day (UTC)' }).getByRole('listitem')).toHaveCount(30);
    await expect(dialog.getByRole('table', { name: 'By model' })).toContainText('No price');
    await dialog.getByRole('tab', { name: 'Device' }).click();
    const devices = dialog.getByRole('table', { name: 'By device' });
    await expect(devices).toContainText('mac-mini');
    await expect(devices).toContainText("Runs as a system unit: it cannot see a user's sessions");
    await expect(devices).toContainText("Turned off in the daemon's settings");
    await dialog.getByRole('tab', { name: 'Repository' }).click();
    await expect(dialog.getByRole('table', { name: 'By repository' })).toContainText('example/anima');
    await dialog.getByRole('button', { name: 'Close' }).click();
    await expect(dialog).toBeHidden();
    expect(watch.pageErrors).toEqual([]);
  });

  test('AIS-020: an address of the old page opens the dialog with its choices, and each choice can change', async ({ page }) => {
    const dialog = await openUsage(page, '?days=90&count=sessions&source=CODEX');
    await expect(dialog.getByRole('radio', { name: '90 days' })).toBeChecked();
    await expect(dialog.getByRole('radio', { name: 'Sessions' })).toBeChecked();
    const models = dialog.getByRole('table', { name: 'By model' });
    await expect(models).toContainText('gpt-5-codex');
    await expect(models).not.toContainText('claude-opus-4');
    const days = dialog.getByRole('list', { name: /for each day \(UTC\)/ }).getByRole('listitem');
    await expect(days).toHaveCount(90);
    await dialog.getByRole('radio', { name: '7 days' }).click();
    await expect(days).toHaveCount(7);
    await expect(models).not.toContainText('claude-opus-4');
  });

  test('a repository of the list limits the dialog to it, and the list stays whole', async ({ page }) => {
    const dialog = await openUsage(page);
    const models = dialog.getByRole('table', { name: 'By model' });
    await expect(models).toContainText('claude-opus-4');
    await dialog.getByRole('tab', { name: 'Repository' }).click();
    const repositories = dialog.getByRole('table', { name: 'By repository' });
    await repositories.getByRole('button', { name: 'example/site', exact: true }).click();
    await expect(repositories.getByRole('button', { name: 'example/site', exact: true })).toHaveAttribute('aria-pressed', 'true');
    await expect(repositories).toContainText('example/anima');
    await dialog.getByRole('tab', { name: 'Model' }).click();
    await expect(models).toContainText('claude-sonnet-4');
    await expect(models).not.toContainText('claude-opus-4');
  });
});

test('AIS-020: with no device the page is an empty state that leads to the Devices page', async ({ browser }) => {
  const context = await browser.newContext();
  const hub = await installSyntheticHub(context, { fixtures: (loaded) => ({ ...loaded, devices: [] }) });
  await hub.signIn();
  const page = await context.newPage();
  await page.goto(`${HUB_ORIGIN}/agents/usage`);
  await expect(page.getByText('No use counts yet')).toBeVisible();
  await expect(page.getByText('To install it, open a device, then Settings, then Daemon.')).toBeVisible();
  await expect(page.getByRole('link', { name: 'Open Devices' })).toBeVisible();
  await context.close();
});
