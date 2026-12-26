import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';
import { checkApprovalFocus } from '../routes/approval';

const REQUEST = '0190a000-0000-7000-8008-000000000113';
const ROUTE = '0190a000-0000-7000-8009-000000000113';
const APPLICATION = '0190a000-0000-7000-8006-000000000113';
const DEVICE = '0190a000-0000-7000-8002-000000000113';
const REVIEW = `/hosting/route-removals/${REQUEST}`;
const DIGEST = 'synthetic-review-digest';
const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h113/hand-off/', import.meta.url));
const CASES: readonly Mode[] = [
  { width: 390, theme: 'dark', dyslexic: false, folder: 'phone-dark' },
  { width: 1280, theme: 'light', dyslexic: false, folder: 'desktop-light' },
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
];
const request = {
  id: REQUEST, revision: 1, state: 'PENDING_REVIEW', blocker: 'OPERATOR_APPROVAL_REQUIRED',
  expiresAt: '2026-12-11T18:30:00Z', reviewPath: REVIEW, receipt: null,
};
const target = {
  routeId: ROUTE, name: 'photos.example.net', kind: 'REDIRECT', access: 'PRIVATE',
  applicationId: APPLICATION, deviceId: DEVICE, port: null, listenPort: null,
  protocol: null, redirectHost: 'photos-legacy.example.net', waitsFor: 'PROOF',
  localRecords: ['CERTIFICATE_AND_KEY', 'TRAFFIC_COUNTERS'],
};
const committed = {
  ...request, state: 'REMOVED', blocker: null,
  receipt: { routeId: ROUTE, removedAt: '2026-12-11T18:12:00Z' },
};

async function installReview(page: Page, phone: boolean): Promise<{ approvals: unknown[]; reads: unknown[] }> {
  const hub = await installSyntheticHub(page.context(), {});
  await hub.signIn();
  const approvals: unknown[] = [];
  const reads: unknown[] = [];
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const payload = route.request().postDataJSON() as { query: string; variables: unknown };
    switch (getOperationAST(parse(payload.query))?.name?.value) {
      case 'ReviewHostingRouteRemoval':
        expect(payload.variables).toEqual({ id: REQUEST });
        await route.fulfill({ json: { data: {
          hostingRouteRemovalReview: { request, target, reviewDigest: DIGEST, issue: null },
        } } });
        break;
      case 'ApproveExactHostingRouteRemoval': {
        approvals.push(payload.variables);
        const receipt = phone && approvals.length === 1
          ? { ...committed, receipt: { ...committed.receipt, routeId: 'wrong-id' } }
          : committed;
        await route.fulfill({ json: { data: { approveHostingRouteRemoval: receipt } } });
        break;
      }
      case 'VerifyRemovedHostingRoute':
        reads.push(payload.variables);
        await route.fulfill({ json: { data: { applicationRoute: reads.length === 1 ? { id: ROUTE } : null } } });
        break;
      default:
        await route.fallback();
    }
  });
  return { approvals, reads };
}

for (const mode of CASES) {
  test(`H113 route removal review and verified receipt at ${mode.width}px ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const phone = mode.width < 600;
    const { approvals, reads } = await installReview(page, phone);
    await page.goto(`${HUB_ORIGIN}${REVIEW}`);
    const review = page.getByRole('region', { name: 'Review route removal' });
    const sections = page.getByRole('navigation', { name: 'Hosting sections' });
    if (phone) {
      // A nested review names the current section but leaves the parent available to open.
      const picker = sections.getByRole('combobox', { name: 'Hosting section' });
      await expect(picker).toBeVisible();
      await expect(picker.locator('option:checked')).toHaveText('Routes');
      await expect(picker).toHaveValue('');
      await expect(picker.locator('option[value="/hosting/routes"]')).toBeEnabled();
    } else {
      await expect(sections.getByRole('link', { name: 'Routes', exact: true })).toHaveAttribute('aria-current', 'page');
    }
    for (const fact of [ROUTE, APPLICATION, DEVICE, target.redirectHost, 'Local certificate and its sealed private key', 'Local traffic counters']) {
      await expect(review.getByText(fact, { exact: true })).toBeVisible();
    }
    expect(approvals).toEqual([]);
    mkdirSync(FOLDER, { recursive: true });
    await page.evaluate(() => document.fonts.ready);
    await checkApprovalFocus(page, 'Approve route removal');
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-review.png` });

    const code = review.getByRole('textbox', { name: 'Authenticator code' });
    await code.fill('123456');
    await code.press('Enter');
    if (phone) {
      await expect(review.getByRole('alert')).toContainText('Read the request again');
      expect(reads).toEqual([]);
      await expect(review.getByRole('button', { name: 'Approve route removal' })).toHaveCount(0);
      await review.getByRole('button', { name: 'Read request again' }).click();
      await expect(code).toHaveValue('');
      await code.fill('234567');
      await review.getByRole('button', { name: 'Approve route removal' }).click();
    }
    await expect(review.getByRole('heading', { name: 'Removal receipt' })).toBeFocused();
    await expect(review.getByRole('status')).toContainText('could not confirm');
    await expect(review.getByText(ROUTE, { exact: true })).toBeVisible();
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-unconfirmed.png` });
    await review.getByRole('button', { name: 'Read original route again' }).click();
    await expect(review.getByRole('status')).toContainText('The original route ID is absent');
    expect(reads).toEqual([{ id: ROUTE }, { id: ROUTE }]);
    expect(approvals).toEqual((phone ? ['123456', '234567'] : ['123456']).map((totpCode) => ({
      input: { id: REQUEST, revision: 1, reviewDigest: DIGEST, totpCode },
    })));
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}-verified.png` });
  });
}
