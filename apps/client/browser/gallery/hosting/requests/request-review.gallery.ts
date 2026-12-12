import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h65/', import.meta.url));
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
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
];

for (const mode of MODES) {
  test(`H65 reviews the exact request before accepting a fresh code at ${mode.width} px`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const hub = await installSyntheticHub(page.context(), {});
    await hub.signIn();
    const approvals: unknown[] = [];
    await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
      const body = route.request().postDataJSON() as { operationName?: string; query: string; variables: unknown };
      if (body.query.includes('query HostingReview')) {
        await route.fulfill({ json: { data: { hostingReview: REQUEST } } });
      } else if (body.query.includes('mutation ApproveHostingReview')) {
        approvals.push(body.variables);
        await route.fulfill({ json: { data: { approveHostingRequest: {
          ...REQUEST, state: 'QUEUED', blocker: null, jobId: 'queued-job', jobState: 'QUEUED',
        } } } });
      } else {
        await route.fallback();
      }
    });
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
    await expect(page.getByText('queued-job', { exact: true })).toBeVisible();
    expect(approvals).toEqual([{ input: {
      id: REQUEST.id, revision: 1, recipeRevision: REQUEST.recipeRevision, totpCode: '123456',
    } }]);
    await expect(page.getByLabel('Authenticator code')).toBeHidden();
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  });
}
