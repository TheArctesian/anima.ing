import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Locator, type Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/hosting-volume/', import.meta.url));

for (const mode of MODES.filter((choice) => !choice.dyslexic)) {
  test.describe(`h105-volume-${mode.folder}`, () => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Hosting gallery is opt-in.');
    test.use({ viewport: { width: mode.width, height: HEIGHT }, colorScheme: mode.theme });
    test.beforeAll(() => mkdirSync(`${FOLDER}${mode.folder}`, { recursive: true }));

    test('attached and reported unused volume details', async ({ page }) => {
      await page.context().addInitScript((stored) => {
        for (const [key, value] of Object.entries(stored)) localStorage.setItem(key, value);
      }, storedSettings(mode));
      await installDesktopShell(page.context(), EVERY_STATE);
      const hub = await installSyntheticHub(page.context(), {});
      await hub.signIn();
      await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
        const wire = route.request().postDataJSON() as { query: string };
        if (getOperationAST(parse(wire.query))?.name?.value !== 'ContainerInventorySummary') {
          await route.fallback();
          return;
        }
        await route.fulfill({ json: { data: { containers: [{
          containerId: 'f'.repeat(64), name: 'ollama', image: 'example.invalid/replacement:1',
          observedState: 'RUNNING', observedHealth: 'HEALTHY', ports: [], createdAt: null,
          managedApplicationId: null,
        }] } } });
      });
      await page.goto(`${HUB_ORIGIN}/hosting/storage`);
      await inspectVolume(page, 'ollama-data');
      const detail = page.getByRole('region', { name: 'Volume details' });
      await expect(detail.getByText('Some consumer identities are unavailable.')).toBeVisible();
      await expect(detail.getByText('Reported references').locator('..')).toContainText('2');
      const link = detail.getByRole('link', { name: 'ollama' });
      const href = await link.getAttribute('href');
      expect(href).toMatch(/\/containers\/[a-f0-9]{64}$/u);
      expect(href).not.toContain('f'.repeat(64));
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ path: `${FOLDER}${mode.folder}/attached.png` });
      await link.click();
      await expect(page.getByText('No matching container on this device.')).toBeVisible();
      await page.goBack();
      await expect(link).toHaveAttribute('href', href ?? '');
      await backToVolumeList(page, detail, 'ollama-data');
      await inspectVolume(page, 'old-data');
      await expect(detail.getByText('Machine cleanup keeps this volume.', { exact: false })).toBeVisible();
      await expect(detail.getByText('Reported unused', { exact: true })).toBeVisible();
      await expect(detail.getByText('No consumer identified in this read.')).toBeVisible();
      await page.screenshot({ path: `${FOLDER}${mode.folder}/unused.png` });

      if (mode.width === 1280) await verifyOlderHub(page, detail);
    });
  });
}

async function verifyOlderHub(page: Page, detail: Locator): Promise<void> {
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const wire = route.request().postDataJSON() as { query: string };
    if (getOperationAST(parse(wire.query))?.name?.value !== 'HostingVolumeDetail') {
      await route.fallback();
      return;
    }
    await route.fulfill({ json: { errors: [{ message: 'Unknown field "observedConsumers" on type "ContainerVolume".' }] } });
  });
  await detail.getByRole('button', { name: 'Refresh' }).click();
  await expect(detail.getByText('Update the Hub to read volume details and consumer identities.', { exact: false })).toBeVisible();
  await backToVolumeList(page, detail, 'old-data');
}

async function backToVolumeList(page: Page, detail: Locator, name: string): Promise<void> {
  // Storage retains the full view. Back to list restores its inspector, a sheet on narrower screens.
  await detail.getByRole('link', { name: 'Back to Storage' }).click();
  await expect(page.getByRole('heading', { name, exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Back to list' }).press('Enter');
  await expect(page.getByRole('button', { name: 'Full details' })).toBeVisible();
  await page.getByRole('button', { name: /^Close( inspector)?$/u }).press('Enter');
  await expect(page.getByRole('button', { name: 'Full details' })).toHaveCount(0);
  const resource = page.getByRole('button', { name, exact: true });
  await expect(resource).toBeVisible();
  await expect(resource).toBeFocused();
}

async function inspectVolume(page: Page, name: string): Promise<void> {
  const resource = page.getByRole('button', { name, exact: true });
  await expect(resource).toBeVisible();
  await resource.press('Enter');
  const inspector = page.getByRole('dialog', { name, exact: true }).or(page.getByRole('complementary', { name, exact: true }));
  const full = inspector.getByRole('button', { name: 'Full details' });
  await expect(full).toBeVisible();
  await full.press('Enter');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Back to list' })).toBeVisible();
  await expect(page.getByRole('heading', { name, exact: true })).toBeVisible();
  const link = page.getByRole('link', { name: 'Open volume details' });
  await expect(link).toHaveAttribute('href', new RegExp('[?]volume=' + name + '$', 'u'));
  await link.press('Enter');
}
