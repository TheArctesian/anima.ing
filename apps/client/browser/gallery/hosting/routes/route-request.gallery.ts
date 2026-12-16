import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h109/', import.meta.url));
const REQUEST = {
  id: '0190a000-0000-7000-8002-000000000011',
  name: 'photos.apps.example.net',
  applicationId: '0190a000-0000-7000-8009-000000000001',
  deviceId: '0190a000-0000-7000-8002-000000000012',
  deviceName: 'atlas',
  publishedPort: 3000,
  access: 'PRIVATE',
  sameSiteAsHub: true,
  revision: 1,
  state: 'PENDING_REVIEW',
  blocker: 'OPERATOR_APPROVAL_REQUIRED',
  expiresAt: '2026-12-11T15:00:00Z',
  routeId: null,
  waitsFor: null,
};
const ROUTE = '0190a000-0000-7000-8030-000000000020';
const MODES: readonly Mode[] = [
  { width: 390, theme: 'dark', dyslexic: false, folder: 'phone-dark' },
  { width: 1280, theme: 'light', dyslexic: false, folder: 'desktop-light' },
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
];

for (const mode of MODES) {
  test(`H109 reviews the exact target and shows the pending route at ${mode.width}px ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const hub = await installSyntheticHub(page.context(), {});
    await hub.signIn();

    const calls: unknown[] = [];
    await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
      const body = route.request().postDataJSON() as { query: string; variables: unknown };
      if (body.query.includes('query ReviewPrivateHostingRoute')) {
        await route.fulfill({ json: { data: { hostingRouteReview: REQUEST } } });
      } else if (body.query.includes('mutation RegisterPrivateHostingRoute')) {
        calls.push(body.variables);
        await route.fulfill({ json: { data: { approveHostingRouteRequest: {
          ...REQUEST, state: 'REGISTERED', blocker: null, routeId: ROUTE, waitsFor: 'PROOF',
        } } } });
      } else {
        await route.fallback();
      }
    });

    await page.goto(`${HUB_ORIGIN}/hosting/routes/requests/${REQUEST.id}`);
    await expect(page.getByRole('heading', { name: 'Review private route' })).toBeVisible();
    await expect(page.getByText(REQUEST.name, { exact: true })).toBeVisible();
    await expect(page.getByText(REQUEST.applicationId, { exact: true })).toBeVisible();
    await expect(page.getByRole('link', { name: REQUEST.deviceName })).toBeVisible();
    await expect(page.getByText(REQUEST.deviceId, { exact: true })).toBeVisible();
    await expect(page.getByText('3000', { exact: true })).toBeVisible();
    await expect(page.getByText('Private HTTPS', { exact: true })).toBeVisible();
    await expect(page.getByText(/This name shares the Hub/)).toBeVisible();
    expect(calls).toHaveLength(0);

    mkdirSync(FOLDER, { recursive: true });
    const approval = page.getByRole('button', { name: 'Approve pending route' });
    await page.getByLabel('Authenticator code').press('Tab');
    await expect(approval).toBeFocused();
    await expect(approval).toBeInViewport({ ratio: 1 });
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    await page.screenshot({ path: `${FOLDER}${mode.folder}-review.png` });
    const code = page.getByLabel('Authenticator code');
    await code.fill('104762');
    await page.getByRole('button', { name: 'Approve pending route' }).click();
    await expect(page.getByRole('heading', { name: 'Waiting for ownership proof' })).toBeFocused();
    await expect(page.getByRole('link', { name: 'Open registered route' })).toHaveAttribute('href', `/hosting/routes?route=${ROUTE}`);
    await expect(code).toBeHidden();
    expect(calls).toEqual([{ input: { id: REQUEST.id, revision: 1, totpCode: '104762' } }]);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    await page.screenshot({ path: `${FOLDER}${mode.folder}-receipt.png` });
  });
}
