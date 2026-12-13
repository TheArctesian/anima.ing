import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import inventory from '../../../../../../crates/anima-cli/tests/it/containers/applications.json' with { type: 'json' };
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h125/', import.meta.url));
const MACHINE = inventory.readable;
const OTHER_DEVICE = inventory.denied.id;
const REQUEST = '0190a000-0000-7000-8001-000000000125';
const RULE = '0190a000-0000-7000-8002-000000000125';
const REVISION = '0190a000-0000-7000-8003-000000000125';
const SAVED_REVISION = '0190a000-0000-7000-8003-000000000126';
const DESTINATION = '0190a000-0000-7000-8004-000000000125';
const INTENT = 'opaque-disposable-review-intent';
const WINDOW = '2026-12-11T20:00:00Z';
const OBSERVED = '2026-12-11T20:00:20Z';
const EXPIRES = '2026-12-11T20:15:00Z';

const desktop: Mode = { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' };
const phone: Mode = { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' };

const draft = {
  id: REQUEST, deviceId: MACHINE.id, ruleId: RULE, ruleRevision: null, revision: REVISION,
  operation: 'UPDATE', state: 'PENDING', expiresAt: EXPIRES,
};
const saved = { ...draft, state: 'APPROVED', ruleRevision: SAVED_REVISION };
const proposal = {
  request: draft, metric: 'CPU', previousThresholdBasisPoints: 7000, proposedThresholdBasisPoints: 7500,
  previousMuteUntil: null, proposedMuteUntil: null, destinationIds: [DESTINATION], approvalIntent: INTENT,
};
const rules = [
  {
    id: RULE, revision: REVISION, metric: 'CPU', thresholdBasisPoints: 7500,
    incident: { id: DESTINATION, openedWindowEnd: WINDOW }, deliveryMuted: true, muteUntil: EXPIRES,
    evidence: { state: 'ABOVE', windowEnd: WINDOW, observedAt: OBSERVED, expectedSlots: 18, observedSlots: 18, minuteMeansPercent: [84, 77, 86] },
  },
  {
    id: SAVED_REVISION, revision: REVISION, metric: 'MEMORY', thresholdBasisPoints: 9000,
    incident: null, deliveryMuted: false, muteUntil: null,
    evidence: { state: 'UNKNOWN', windowEnd: WINDOW, observedAt: OBSERVED, expectedSlots: 18, observedSlots: 6, minuteMeansPercent: [0, null, null] },
  },
];

async function attach(page: Page, mode: Mode): Promise<void> {
  await page.setViewportSize({ width: mode.width, height: HEIGHT });
  await page.emulateMedia({ colorScheme: mode.theme });
  await page.context().addInitScript((settings) => {
    for (const [name, value] of Object.entries(settings)) localStorage.setItem(name, value);
  }, storedSettings(mode));
  const hub = await installSyntheticHub(page.context());
  await hub.signIn();
  await installDesktopShell(page.context(), EVERY_STATE);
}

async function screenshot(page: Page, name: string): Promise<void> {
  mkdirSync(FOLDER, { recursive: true });
  await page.evaluate(() => document.fonts.ready);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  await page.screenshot({ animations: 'disabled', path: `${FOLDER}/${name}.png` });
}

test('H125 reads exact machine threshold evidence after opening the panel', async ({ page }) => {
  test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Open the synthetic desktop shell explicitly.');
  await attach(page, desktop);
  let reads = 0;
  let supported = true;
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const wire = route.request().postDataJSON() as { query: string; variables: object };
    switch (getOperationAST(parse(wire.query))?.name?.value) {
      case 'DeviceThresholdMachineAlerts':
        expect(wire.variables).toEqual({ device: MACHINE.id });
        reads += 1;
        await route.fulfill({ json: supported
          ? { data: { deviceThresholdAlerts: rules } }
          : { errors: [{ message: 'Threshold observations unavailable', extensions: { code: 'FORBIDDEN' } }] } });
        break;
      case 'HostingMachines':
        await route.fulfill({ json: { data: { devices: { edges: [{ node: {
          ...MACHINE, status: 'UP', metricsSource: 'DAEMON', readings: null, metricsStale: false, work: null,
          ssh: { enabled: true, credentialStored: true, hostKey: { __typename: 'HostKey', algorithm: 'ssh-ed25519' } },
        } }], pageInfo: { hasNextPage: false, endCursor: null } } } } });
        break;
      case 'Containers':
        await route.fulfill({ json: { data: { containers: [] } } });
        break;
      case 'ContainerStorage':
        await route.fulfill({ json: { data: { containerStorage: { images: [], volumes: [], usage: [] } } } });
        break;
      case 'HostingDaemonVersion':
        return route.fulfill({ json: { data: { device: null } } });
      case 'HostingMachineTools':
        await route.fulfill({ json: { data: { capabilities: [] } } });
        break;
      case 'HostingApplyTargets':
        await route.fulfill({ json: { data: { applicationApplyTargets: [MACHINE] } } });
        break;
      default:
        await route.fallback();
    }
  });
  await page.goto(`${HUB_ORIGIN}/hosting/machines/${MACHINE.id}`);
  const thresholds = page.getByRole('region', { name: 'CPU & memory thresholds' });
  await expect(thresholds).toBeVisible();
  expect(reads).toBe(0);
  await thresholds.getByRole('button', { name: 'Read thresholds' }).click();
  await expect(thresholds.getByText('Above threshold')).toBeVisible();
  await expect(thresholds.getByText('Incomplete evidence')).toBeVisible();
  await expect(thresholds.getByText('0%', { exact: true })).toBeVisible();
  await expect(thresholds.getByLabel('Unavailable summary')).toHaveCount(2);
  await expect(thresholds.getByText('6 of 18')).toBeVisible();
  expect(reads).toBe(1);
  await thresholds.scrollIntoViewIfNeeded();
  await screenshot(page, `${desktop.folder}-thresholds`);
  supported = false;
  await thresholds.getByRole('button', { name: 'Refresh' }).click();
  await expect(thresholds.getByRole('status')).toHaveText('Threshold observations are unavailable for this device.');
  await expect(page.getByRole('heading', { name: 'Workloads' })).toBeVisible();
  await thresholds.getByRole('button', { name: 'Hide thresholds' }).click();
  await expect(thresholds.getByRole('status')).toHaveCount(0);
  expect(reads).toBe(2);
});

test('H125 re-reads the original approved receipt after a lost Browser reply', async ({ page }) => {
  test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Open the synthetic desktop shell explicitly.');
  await attach(page, phone);
  let approved = false;
  let mismatch = true;
  let mutations = 0;
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const wire = route.request().postDataJSON() as { query: string; variables: object };
    switch (getOperationAST(parse(wire.query))?.name?.value) {
      case 'DeviceThresholdRequestReview':
        expect(wire.variables).toEqual({ id: REQUEST });
        await route.fulfill({ json: { data: { deviceThresholdReview: mismatch
          ? { ...proposal, request: { ...draft, deviceId: OTHER_DEVICE } }
          : approved ? { ...proposal, approvalIntent: null, request: saved } : proposal } } });
        break;
      case 'DeviceThresholdApprovalForReview':
        mutations += 1;
        expect(wire.variables).toEqual({ id: REQUEST, revision: REVISION, intent: INTENT });
        approved = true;
        await route.abort();
        break;
      default:
        await route.fallback();
    }
  });
  await page.goto(`${HUB_ORIGIN}/hosting/machines/${MACHINE.id}/thresholds/review/${REQUEST}`);
  await expect(page.getByRole('heading', { name: 'Threshold review unavailable' })).toBeVisible();
  expect(mutations).toBe(0);
  mismatch = false;
  await page.getByRole('button', { name: 'Read again' }).click();
  await expect(page.getByRole('heading', { name: 'Update threshold rule' })).toBeVisible();
  await expect(page.getByText('75%', { exact: true })).toBeVisible();
  await expect(page.locator('dt').filter({ hasText: /threshold/u })).toHaveText(['Current threshold', 'Proposed threshold']);
  await expect(page.getByText(MACHINE.id, { exact: true })).toBeVisible();
  await expect(page.getByText(REQUEST, { exact: true })).toBeVisible();
  await expect(page.getByText(INTENT)).toHaveCount(0);
  await screenshot(page, `${phone.folder}-review`);
  await page.getByRole('button', { name: 'Confirm threshold change' }).click();
  await expect(page.getByRole('button', { name: 'Read request' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Confirm threshold change' })).toHaveCount(0);
  await page.getByRole('button', { name: 'Read request' }).click();
  await expect(page.getByRole('heading', { name: 'Threshold change approved' })).toBeVisible();
  await expect(page.getByText(SAVED_REVISION)).toBeVisible();
  expect(mutations).toBe(1);
  await screenshot(page, `${phone.folder}-receipt`);
  await page.reload();
  await expect(page.getByRole('heading', { name: 'Threshold change approved' })).toBeVisible();
  expect(mutations).toBe(1);
});
