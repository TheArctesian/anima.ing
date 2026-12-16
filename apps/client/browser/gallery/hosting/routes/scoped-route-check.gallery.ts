import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h111-review/', import.meta.url));
const ID = '0190a000-0000-7000-8001-000000000111';
const ROUTE = '0190a000-0000-7000-8005-000000000111';
const APP = '0190a000-0000-7000-8009-000000000111';
const DEVICE = '0190a000-0000-7000-8002-000000000002';
const modes: readonly Mode[] = [
  { width: 390, theme: 'dark', dyslexic: false, folder: 'phone-dark' },
  { width: 1280, theme: 'light', dyslexic: false, folder: 'desktop-light' },
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
];

const proposal = {
  id: ID, revision: 1, routeId: ROUTE, name: 'photos.apps.example.net', kind: 'WEB', access: 'PRIVATE',
  applicationId: APP, deviceId: DEVICE, port: 3000, listenPort: null, protocol: null,
  expiresAt: '2026-12-11T20:30:00Z', rule: 'HUB_BOUND_TXT',
  state: 'PENDING_REVIEW', blocker: 'OPERATOR_APPROVAL_REQUIRED', receipt: null,
};
const outcome = {
  ...proposal, state: 'CHECKED', blocker: null, receipt: {
    routeId: ROUTE, checkedAt: '2026-12-11T20:10:30Z', observation: 'NOT_VERIFIED',
    proof: 'WAITING', failedReads: 1, waitsFor: 'PROOF',
  },
};

for (const mode of modes) {
  test(`H111 reviews exact route and reads the original receipt after a lost reply at ${mode.width}px ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Open the synthetic desktop shell explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [name, value] of Object.entries(settings)) localStorage.setItem(name, value);
    }, storedSettings(mode));
    const hub = await installSyntheticHub(page.context());
    await hub.signIn();
    await installDesktopShell(page.context(), EVERY_STATE);
    let approved = false;
    let requests = 0;
    await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
      const wire = route.request().postDataJSON() as { query: string; variables: object };
      switch (getOperationAST(parse(wire.query))?.name?.value) {
        case 'ReviewHostingRouteCheck':
          expect(wire.variables).toEqual({ id: ID });
          await route.fulfill({ json: { data: { hostingRouteCheckReview: approved ? outcome : proposal } } });
          break;
        case 'SavedProofForReview':
          expect(wire.variables).toEqual({ id: ROUTE });
          await route.fulfill({ json: { data: { applicationRoute: {
            ...proposal, id: ROUTE, proof: 'WAITING', checkedAt: null,
          } } } });
          break;
        case 'ApproveHostingRouteCheck':
          expect(wire.variables).toEqual({ input: { id: ID, revision: 1, totpCode: '123456' } });
          requests += 1;
          approved = true;
          await route.abort();
          break;
        default:
          await route.fallback();
      }
    });
    await page.goto(`${HUB_ORIGIN}/hosting/routes/check/${ID}`);
    await expect(page.getByRole('heading', { name: 'Review route DNS check' })).toBeVisible();
    await expect(page.getByText(proposal.name)).toBeVisible();
    await expect(page.getByText('Waiting for proof', { exact: true })).toBeVisible();
    await expect(page.getByText('the Hub may start serving', { exact: false })).toBeVisible();
    await expect(page.getByText('the Hub may stop serving', { exact: false })).toBeVisible();
    mkdirSync(FOLDER, { recursive: true });
    await page.evaluate(() => document.fonts.ready);
    const approval = page.getByRole('button', { name: 'Approve DNS check' });
    await page.getByLabel('Authenticator code').press('Tab');
    await expect(approval).toBeFocused();
    await expect(approval).toBeInViewport({ ratio: 1 });
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}/${mode.folder}-review.png` });

    await page.getByLabel('Authenticator code').fill('123456');
    await page.getByRole('button', { name: 'Approve DNS check' }).click();
    await expect(page.getByRole('alert')).toContainText('Read this request again');
    await expect(page.getByRole('button', { name: 'Approve DNS check' })).toBeDisabled();
    await page.getByRole('button', { name: 'Read again' }).click();
    await expect(page.getByRole('heading', { name: 'Ownership not verified' })).toBeVisible();
    await expect(page.getByRole('region', { name: 'DNS check receipt' })).toContainText('Waiting for ownership proof');
    await expect(page.getByLabel('Authenticator code')).toHaveCount(0);
    expect(requests).toBe(1);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    await page.screenshot({ animations: 'disabled', path: `${FOLDER}/${mode.folder}-receipt.png` });

    await page.reload();
    await expect(page.getByRole('heading', { name: 'Ownership not verified' })).toBeVisible();
    expect(requests).toBe(1);
  });
}
