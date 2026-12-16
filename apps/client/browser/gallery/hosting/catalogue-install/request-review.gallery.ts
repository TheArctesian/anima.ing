import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h65/', import.meta.url));
const PROGRESS = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h76/', import.meta.url));
const OPERATION = '0190a000-0000-7000-8002-000000000013';
const APPLICATION = '0190a000-0000-7000-8002-000000000014';
const REQUEST = {
  id: '0190a000-0000-7000-8002-000000000011',
  entryId: 'vaultwarden',
  entryName: 'Vaultwarden',
  entryVersion: '1.34.3',
  deviceId: '0190a000-0000-7000-8002-000000000012',
  deviceName: 'atlas',
  needsOpenToNetwork: true,
  revision: 1,
  recipeRevision: 'b'.repeat(64),
  state: 'PENDING_REVIEW',
  blocker: 'OPERATOR_APPROVAL_REQUIRED',
  expiresAt: '2026-12-11T15:00:00Z',
  jobId: null,
  jobState: null,
  applicationId: null,
};
const MODES: readonly Mode[] = [
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 1600, theme: 'light', dyslexic: false, folder: 'desktop-light' },
  { width: 390, theme: 'dark', dyslexic: false, folder: 'phone-dark' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
];

async function installReviewFixture(page: Page): Promise<{ approvals: unknown[]; installReads: () => number }> {
  const approvals: unknown[] = [];
  let installReads = 0;
  let approved = false;
  const receipt = { ...REQUEST, state: 'QUEUED', blocker: null, jobId: OPERATION, jobState: 'QUEUED', applicationId: APPLICATION };
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const body = route.request().postDataJSON() as { operationName?: string; query: string; variables: unknown };
    if (body.query.includes('query HostingReview')) {
      await route.fulfill({ json: { data: { hostingReview: approved ? receipt : REQUEST } } });
    } else if (body.query.includes('mutation ApproveHostingReview')) {
      approvals.push(body.variables);
      approved = true;
      await route.fulfill({ json: { data: { approveHostingRequest: receipt } } });
    } else if (body.query.includes('query HostingInstallObservation')) {
      installReads++;
      expect(body.variables).toEqual({ id: OPERATION });
      expect(body.query).not.toMatch(/\breason\b|\blog\b/);
      await route.fulfill({ json: { data: { applicationApply: {
        id: OPERATION, applicationId: APPLICATION,
        deviceId: installReads === 1 ? 'foreign-device' : REQUEST.deviceId,
        state: 'done', health: 'unhealthy',
      } } } });
    } else {
      await route.fallback();
    }
  });
  return { approvals, installReads: () => installReads };
}

for (const mode of MODES) {
  test(`H65 reviews the exact request and H76 resumes the same install at ${mode.width} px in ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const hub = await installSyntheticHub(page.context(), {});
    await hub.signIn();
    const { approvals, installReads } = await installReviewFixture(page);
    await page.goto(`${HUB_ORIGIN}/hosting/requests/${REQUEST.id}`);
    await expect(page.getByRole('heading', { name: 'Review catalogue install' })).toBeVisible();
    await expect(page.getByText(REQUEST.recipeRevision)).toBeVisible();
    await expect(page.getByRole('link', { name: REQUEST.deviceName })).toBeVisible();
    await expect(page.getByText(REQUEST.deviceId, { exact: true })).toBeVisible();
    await expect(page.getByText(/Vaultwarden · 1.34.3/)).toBeVisible();
    expect(approvals).toEqual([]);
    mkdirSync(FOLDER, { recursive: true });
    await page.screenshot({ path: `${FOLDER}${mode.folder}-review.png` });
    await page.getByLabel('Authenticator code').fill('123456');
    await page.getByRole('button', { name: 'Approve and queue install' }).click();
    await expect(page.getByText(OPERATION, { exact: true })).toBeVisible();
    expect(approvals).toEqual([{ input: {
      id: REQUEST.id, revision: 1, recipeRevision: REQUEST.recipeRevision, totpCode: '123456',
    } }]);
    await expect(page.getByLabel('Authenticator code')).toBeHidden();
    const progress = page.getByRole('region', { name: 'Install progress' });
    await expect(progress.getByText('The latest operation status is unavailable.')).toBeVisible();
    await expect(progress.getByText('Unavailable', { exact: true })).toHaveCount(2);
    mkdirSync(PROGRESS, { recursive: true });
    await page.screenshot({ path: `${PROGRESS}${mode.folder}-unavailable.png` });
    await expect(progress.getByText('Unhealthy', { exact: true })).toBeHidden();
    await progress.getByRole('button', { name: 'Retry status read' }).click();
    await expect(progress.getByText('Completed', { exact: true })).toBeVisible();
    await expect(progress.getByText('Unhealthy', { exact: true })).toBeVisible();
    await page.reload();
    await expect(progress.getByText('Unhealthy', { exact: true })).toBeVisible();
    expect(approvals).toHaveLength(1);
    expect(installReads()).toBe(3);
    mkdirSync(PROGRESS, { recursive: true });
    await page.screenshot({ path: `${PROGRESS}${mode.folder}-completed.png` });
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  });
}
