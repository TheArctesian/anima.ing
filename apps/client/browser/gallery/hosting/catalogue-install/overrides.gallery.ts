import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { breakpoint } from '../../../../src/lib/motion/tokens';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h75/', import.meta.url));
const MACHINE = '0190a000-0000-7000-8002-000000000012';
const APPLICATION = '0190a000-0000-7000-8002-000000000014';
const REQUEST = '0190a000-0000-7000-8002-000000000011';
const OPERATION = '0190a000-0000-7000-8002-000000000013';
const ENTRY = 'relay';
const DIGEST = 'a'.repeat(64);
const REVISION = 'b'.repeat(64);
const PATH = `/hosting/catalogue/overrides/${REQUEST}`;
const PROPOSAL = {
  entryId: ENTRY, deviceId: MACHINE, recipeRevision: REVISION,
  changes: [
    { slot: 'local-port', value: { publishedPort: 41001 } },
    { slot: 'display-enabled', value: { environmentBoolean: true } },
  ],
};

function port(publishedPort: number) {
  return { __typename: 'CatalogueOverridePortValue', service: 'relay', publishedPort, containerPort: 8080, protocol: 'TCP', bindScope: 'LOOPBACK_IPV4' };
}
function flag(enabled: boolean) {
  return { __typename: 'CatalogueOverrideBooleanValue', enabled };
}
const RECIPE = { id: ENTRY, name: 'Relay', version: '1.2', hostingRevision: REVISION, overrideSlots: [
  { id: 'local-port', label: 'Loopback host port', kind: 'PUBLISHED_PORT', minimum: 8000, maximum: 42000, choices: [], default: port(8080) },
  { id: 'display-enabled', label: 'Display details', kind: 'ENVIRONMENT_BOOLEAN', minimum: null, maximum: null, choices: [], default: flag(false) },
] };
const PLAN = {
  digest: DIGEST, entryId: ENTRY, entryName: RECIPE.name, entryVersion: RECIPE.version, recipeRevision: REVISION,
  deviceId: MACHINE, deviceName: 'Atlas Lab', imageDigests: [`sha256:${'c'.repeat(64)}`],
  effective: [
    { slot: 'local-port', label: 'Loopback host port', default: port(8080), effective: port(41001) },
    { slot: 'display-enabled', label: 'Display details', default: flag(false), effective: flag(true) },
  ],
};
const ADMISSION_TIME = Date.parse('2026-12-11T20:10:05.000Z');
const MODES: readonly Mode[] = [
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 1600, theme: 'light', dyslexic: false, folder: 'desktop-light' },
  { width: 390, theme: 'dark', dyslexic: false, folder: 'phone-dark' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
];

async function fixture(page: Page) {
  const operations: string[] = [];
  let checkedAt = 0;
  let approved = false;
  const pending = {
    id: REQUEST, revision: 1, expiresAt: new Date(ADMISSION_TIME + 600_000).toISOString(), state: 'PENDING_REVIEW',
    blocker: 'OPERATOR_APPROVAL_REQUIRED', reviewPath: PATH, applicationId: APPLICATION, plan: PLAN,
    jobId: null, jobState: null, health: null, outcome: null,
  };
  function current() {
    return {
      ...pending,
      ...(approved ? { state: 'QUEUED', blocker: null, jobId: OPERATION, jobState: 'DONE', health: 'NO_CHECK' } : {}),
      admission: checkedAt === 0
        ? { state: 'NOT_CHECKED', reason: null, readAt: null, expiresAt: null }
        : { state: 'CHECKED', reason: null, readAt: new Date(checkedAt).toISOString(), expiresAt: new Date(checkedAt + 45_000).toISOString() },
    };
  }
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const body = route.request().postDataJSON() as { query: string; variables: Record<string, unknown> };
    if (body.query.includes('query CatalogueOverrideRecipe')) {
      await route.fulfill({ json: { data: { catalogueEntry: RECIPE } } });
    } else if (body.query.includes('query HostingApplyTargets')) {
      await route.fulfill({ json: { data: { applicationApplyTargets: [{ id: MACHINE, name: 'Atlas Lab' }] } } });
    } else if (body.query.includes('query PreviewCatalogueOverride')) {
      operations.push('preview');
      expect(body.variables).toEqual({ input: PROPOSAL });
      await route.fulfill({ json: { data: { catalogueOverridePlan: PLAN } } });
    } else if (body.query.includes('mutation PrepareCatalogueOverride')) {
      operations.push('prepare');
      const { input } = body.variables as { input: { idempotencyKey: string } };
      expect(input).toEqual({ proposal: PROPOSAL, planDigest: DIGEST, idempotencyKey: expect.stringMatching(/^[0-9a-f-]{36}$/) });
      await route.fulfill({ json: { data: { prepareCatalogueOverride: current() } } });
    } else if (body.query.includes('query CatalogueOverrideReview')) {
      expect(body.variables).toEqual({ id: REQUEST });
      await route.fulfill({ json: { data: { catalogueOverrideReview: current() } } });
    } else if (body.query.includes('mutation CheckCatalogueOverride')) {
      operations.push('check');
      expect(body.variables).toEqual({ id: REQUEST, revision: 1 });
      checkedAt = await page.evaluate(() => Date.now());
      await route.fulfill({ json: { data: { checkCatalogueOverrideAdmission: current() } } });
    } else if (body.query.includes('mutation ApproveCatalogueOverride')) {
      operations.push('approve');
      expect(body.variables).toEqual({ input: { id: REQUEST, revision: 1, planDigest: DIGEST, totpCode: '123456' } });
      approved = true;
      await route.fulfill({ json: { data: { approveCatalogueOverride: { ...current(), applicationId: "foreign-application" } } } });
    } else {
      await route.fallback();
    }
  });
  return operations;
}

async function verifyRecheck(page: Page, mode: Mode, operations: readonly string[]): Promise<void> {
  if (mode.folder === 'desktop-light') {
    await page.getByLabel('Authenticator code').fill('777777');
    await page.clock.setFixedTime(ADMISSION_TIME + 5_000);
    await page.getByRole('button', { name: 'Check machine' }).click();
    await expect(page.getByLabel('Authenticator code')).toHaveValue('');
    await page.getByLabel('Authenticator code').fill('666666');
    await page.getByRole('button', { name: 'Refresh status' }).click();
    await expect(page.getByLabel('Authenticator code')).toHaveValue('');
  }
  if (mode.folder === 'phone-dark') {
    await page.getByLabel('Authenticator code').fill('888888');
    await page.clock.setFixedTime(ADMISSION_TIME + 45_000);
    await expect(page.getByText('Check expired', { exact: true })).toBeVisible();
    await expect(page.getByLabel('Authenticator code')).toBeHidden();
    await expect(page.getByRole('button', { name: 'Approve and queue apply' })).toBeHidden();
    await expect(page.getByRole('button', { name: 'Check machine' })).toBeVisible();
    expect(operations).toEqual(['preview', 'prepare', 'check']);
    await page.screenshot({ path: `${FOLDER}${mode.folder}-expired.png` });
    await page.getByRole('button', { name: 'Check machine' }).click();
    await expect(page.getByLabel('Authenticator code')).toHaveValue('');
  }
}

for (const mode of MODES) {
  test(`H75 reviews typed Catalogue settings at ${mode.width} px in ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.clock.setFixedTime(ADMISSION_TIME);
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const hub = await installSyntheticHub(page.context(), {});
    await hub.signIn();
    const operations = await fixture(page);
    await page.goto(`${HUB_ORIGIN}/hosting/catalogue/settings/${ENTRY}`);
    await expect(page.getByRole('heading', { name: 'Configure Relay' })).toBeVisible();
    await expectCatalogueSection(page, mode);
    await page.getByRole('combobox', { name: 'Machine', exact: true }).selectOption(MACHINE);
    await page.getByLabel(/^Loopback host port/).fill('41001');
    await page.getByLabel('Display details').selectOption('true');
    await page.getByRole('button', { name: 'Preview exact settings' }).press('Enter');
    await expect(page.getByText('127.0.0.1:41001 → relay:8080')).toBeVisible();
    await expect(page.getByText('127.0.0.1:8080 → relay:8080')).toBeVisible();
    expect(operations).toEqual(['preview']);
    mkdirSync(FOLDER, { recursive: true });
    await page.screenshot({ path: `${FOLDER}${mode.folder}-configuration.png`, fullPage: true });
    await page.getByRole('button', { name: 'Prepare review request' }).click();
    await expect(page.getByText(/Open the review in a separate browser session/)).toBeVisible();
    expect(operations).toEqual(['preview', 'prepare']);

    // This synthetic browser impersonates the separate operator session for the review.
    await page.getByRole('link', { name: 'Review request' }).click();
    await expect(page.getByRole('heading', { name: 'Review Relay configuration' })).toBeVisible();
    await expectCatalogueSection(page, mode);
    await expect(page.getByLabel('Authenticator code')).toBeHidden();
    await page.getByRole('button', { name: 'Check machine' }).click();
    await expect(page.getByText('Checked', { exact: true })).toBeVisible();
    const admissionTimes = page.getByRole('region', { name: 'Machine admission' }).locator('time');
    await expect(admissionTimes).toHaveCount(2);
    expect(await admissionTimes.first().innerText()).not.toBe(await admissionTimes.last().innerText());
    await expect(page.getByLabel('Authenticator code')).toBeVisible();
    if (mode.width < 560) {
      await page.getByLabel('Authenticator code').evaluate((input) => input.scrollIntoView({ block: 'center' }));
    }
    await page.screenshot({ path: `${FOLDER}${mode.folder}-review.png`, fullPage: mode.width >= 560 });

    await verifyRecheck(page, mode, operations);
    await page.getByLabel('Authenticator code').fill('123456');
    await page.getByRole('button', { name: 'Approve and queue apply' }).click();
    await expect(page.getByRole('alert')).toContainText('Approval could not be confirmed.');
    await expect(page.getByText(OPERATION, { exact: true })).toBeHidden();
    await expect(page.getByRole('button', { name: 'Approve and queue apply' })).toBeHidden();
    await page.getByRole('button', { name: 'Refresh status' }).click();
    await expect(page.getByText(OPERATION, { exact: true })).toBeVisible();
    await expect(page.getByText('No check', { exact: true })).toBeVisible();
    expect(operations).toEqual(mode.folder === 'phone-dark' || mode.folder === 'desktop-light'
      ? ['preview', 'prepare', 'check', 'check', 'approve']
      : ['preview', 'prepare', 'check', 'approve']);
    if (mode.width < 560) {
      await page.getByText(OPERATION, { exact: true }).evaluate((job) => job.scrollIntoView({ block: 'center' }));
    }
    await page.screenshot({ path: `${FOLDER}${mode.folder}-receipt.png`, fullPage: mode.width >= 560 });
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  });
}

async function expectCatalogueSection(page: Page, mode: Mode): Promise<void> {
  const sections = page.getByRole('navigation', { name: 'Hosting sections' });
  if (mode.width < breakpoint.compact.maxPx) {
    // A nested page names its section but keeps the parent option available to navigate back.
    const picker = sections.getByRole('combobox', { name: 'Hosting section' });
    await expect(picker).toHaveValue('');
    await expect(picker.locator('option:checked')).toHaveText('Catalogue');
    await expect(picker.locator('option[value="/hosting/catalogue"]')).toBeEnabled();
  } else {
    await expect(sections.getByRole('link', { name: 'Catalogue' })).toHaveAttribute('aria-current', 'page');
  }
}
