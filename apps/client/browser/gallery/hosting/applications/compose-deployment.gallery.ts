import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h85/', import.meta.url));
const DEVICE = '0190a000-0000-7000-8002-000000000085';
const APPLICATION = '0190a000-0000-7000-8006-000000000085';
const APPLY = '0190a000-0000-7000-8008-000000000085';
const FIRST = 'services:\n  front:\n    image: example.invalid/front:1\n';
const REVIEWED = FIRST.replace(':1', ':2');
const ENVIRONMENT = 'EXAMPLE_TOKEN=synthetic-review-marker';
const receipt = { id: APPLY, applicationId: APPLICATION, deviceId: DEVICE, state: 'queued', reason: null, health: null };
const MODES: readonly Mode[] = [
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
  { width: 320, theme: 'dark', dyslexic: false, folder: 'small-dark' },
  { width: 1440, theme: 'light', dyslexic: false, folder: 'desktop-light' },
];

async function installDeployment(page: Page): Promise<{ queued: unknown[]; reads: unknown[]; acceptStatus: () => void }> {
  const hub = await installSyntheticHub(page.context(), {});
  await hub.signIn();
  const queued: unknown[] = [];
  const reads: unknown[] = [];
  let accepted = false;
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const wire = route.request().postDataJSON() as { query: string; variables: unknown };
    switch (getOperationAST(parse(wire.query))?.name?.value) {
      case 'HostingApplyTargets':
        await route.fulfill({ json: { data: { applicationApplyTargets: [{ id: DEVICE, name: 'atlas' }] } } });
        break;
      case 'HostingQueueApply':
        queued.push(wire.variables);
        await route.fulfill({ json: { data: { queueApplicationApply: receipt } } });
        break;
      case 'HostingApplyStatus':
        reads.push(wire.variables);
        await route.fulfill({ json: { data: { applicationApply: !accepted
          ? { ...receipt, id: 'wrong-apply', state: 'done', health: 'healthy' }
          : { ...receipt, state: 'done', health: 'unhealthy' } } } });
        break;
      default:
        await route.fallback();
    }
  });
  return { queued, reads, acceptStatus: () => { accepted = true; } };
}

for (const mode of MODES) {
  test(`H85 reviews exact Compose submission and retries the same receipt at ${mode.width}px`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const { queued, reads, acceptStatus } = await installDeployment(page);
    await page.goto(`${HUB_ORIGIN}/hosting`);
    await page.getByRole('button', { name: 'Deploy Compose' }).click();
    const dialog = page.getByRole('dialog', { name: 'Deploy Compose' });
    await dialog.getByRole('textbox', { name: 'Compose file' }).fill(FIRST);
    await dialog.getByText('Update an existing application', { exact: true }).click();
    await dialog.getByRole('textbox', { name: 'Application ID' }).fill(APPLICATION);
    await dialog.getByRole('checkbox', { name: 'Pull images again' }).uncheck();
    await dialog.getByRole('checkbox', { name: 'Keep the previous version' }).uncheck();
    await dialog.getByRole('button', { name: 'Review deployment' }).click();
    const review = dialog.getByRole('region', { name: 'Review deployment' });
    await expect(review.getByText('None', { exact: true })).toBeVisible();
    expect(queued).toEqual([]);
    await dialog.getByRole('button', { name: 'Edit draft' }).click();
    await expect(dialog.getByRole('combobox', { name: 'Target device' })).toBeFocused();
    await dialog.getByRole('textbox', { name: 'Compose file' }).fill(REVIEWED);
    await dialog.getByRole('radio', { name: 'Environment file' }).click();
    await dialog.getByRole('textbox', { name: 'Variables' }).fill(ENVIRONMENT);
    await dialog.getByRole('button', { name: 'Review deployment' }).click();
    await expect(review.getByRole('heading')).toBeFocused();
    for (const exact of [DEVICE, APPLICATION, 'Reuse recorded image digests', 'Discard', 'Attached']) {
      await expect(review.getByText(exact, { exact: true })).toBeVisible();
    }
    await expect(review).not.toContainText(ENVIRONMENT);
    await expect(dialog.locator('textarea')).toHaveCount(0);
    expect(queued).toEqual([]);
    mkdirSync(FOLDER, { recursive: true });
    await page.evaluate(() => document.fonts.ready);
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-review.png` });
    await dialog.getByRole('button', { name: 'Queue apply' }).click();
    await expect(dialog.getByText(APPLY, { exact: true })).toBeVisible();
    expect(queued).toEqual([{ input: {
      deviceId: DEVICE, applicationId: APPLICATION, composeFile: REVIEWED, environmentFile: ENVIRONMENT,
      pull: false, keepPrevious: false,
    } }]);
    await expect(dialog.getByText('The Hub returned a different apply receipt.', { exact: false })).toBeVisible();
    await expect(dialog.getByText(APPLY, { exact: true })).toBeVisible();
    acceptStatus();
    const previousReads = reads.length;
    await dialog.getByRole('button', { name: 'Check status' }).click();
    await expect(dialog.getByText('Applied. The application reported an unhealthy service.')).toBeVisible();
    await expect(dialog.getByRole('button', { name: 'Go back to earlier images' })).toHaveCount(0);
    expect(reads.length).toBeGreaterThan(previousReads);
    expect(reads).toEqual(reads.map(() => ({ id: APPLY })));
    expect(queued).toHaveLength(1);
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-result.png` });
  });
}
