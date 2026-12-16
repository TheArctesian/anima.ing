import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../../shots';
import { installDesktopShell } from '../../threads/desktop-shell';
import { EVERY_STATE } from '../../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/code-shell/h77/', import.meta.url));
const MACHINE = '0190a000-0000-7000-8002-000000000012';
const REQUEST = '0190a000-0000-7000-8002-000000000011';
const FIRST = '0190a000-0000-7000-8002-000000000013';
const SECOND = '0190a000-0000-7000-8002-000000000014';
const APPLICATION = '0190a000-0000-7000-8002-000000000015';
const QUEUED_AT = '2026-12-11T15:00:00Z';
const MODES: readonly Mode[] = [
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 1600, theme: 'light', dyslexic: false, folder: 'desktop-light' },
  { width: 390, theme: 'dark', dyslexic: false, folder: 'phone-dark' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
];

function recovery(after: unknown) {
  const common = { applicationId: APPLICATION, deviceId: MACHINE, queuedAt: QUEUED_AT };
  const rows = after === null
    ? [{ ...common, operationId: FIRST, requestId: REQUEST, source: 'HANDOFF', state: 'RUNNING', failure: null, observedHealth: null }]
    : [{ ...common, operationId: SECOND, requestId: null, source: 'DIRECT', state: 'DONE', failure: null, observedHealth: 'UNHEALTHY' }];
  return { rows, nextCursor: after === null ? 'synthetic-next-cursor' : null };
}

async function fixture(page: Page): Promise<unknown[]> {
  const reads: unknown[] = [];
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const body = route.request().postDataJSON() as { query: string; variables: { input?: { after?: string | null }; id?: string } };
    expect(body.query).not.toContain('mutation');
    if (body.query.includes('query HostingApplyRecoveryPage')) {
      reads.push(body.variables.input);
      await route.fulfill({ json: { data: { hostingApplyRecovery: recovery(body.variables.input?.after ?? null) } } });
    } else if (body.query.includes('query HostingInstallObservation')) {
      expect(body.variables.id).toBe(SECOND);
      await route.fulfill({ json: { data: { applicationApply: {
        id: SECOND, state: 'done', health: 'unhealthy', applicationId: APPLICATION, deviceId: MACHINE,
      } } } });
    } else if (body.query.includes('query HostingMachines')) {
      await route.fulfill({ json: { data: { devices: {
        pageInfo: { hasNextPage: false, endCursor: null },
        edges: [{ node: { id: MACHINE, name: 'Atlas', status: 'UP', metricsSource: 'SSH', readings: null, ssh: { enabled: true } } }],
      } } } });
    } else {
      await route.fallback();
    }
  });
  return reads;
}

for (const mode of MODES) {
  test(`H77 recovers a lost operation ID after reload at ${mode.width} px in ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const hub = await installSyntheticHub(page.context(), {});
    await hub.signIn();
    const reads = await fixture(page);
    await page.goto(`${HUB_ORIGIN}/hosting/install-history?device=${MACHINE}`);
    await expect(page.getByRole('heading', { name: 'Recover installs' })).toBeVisible();
    await expect(page.getByRole('link', { name: 'Open receipt' })).toHaveAttribute('href', `/hosting/requests/${REQUEST}`);
    await page.getByRole('button', { name: 'Load older installs' }).click();
    await expect(page.getByText(SECOND, { exact: true })).toBeVisible();
    await page.getByRole('button', { name: 'Inspect operation' }).click();
    const progress = page.getByRole('region', { name: 'Install progress' });
    await expect(progress.getByText('Unhealthy', { exact: true })).toBeInViewport();
    await expect(progress.getByText('Completed', { exact: true })).toBeVisible();
    await expect(progress.getByText('Observed health', { exact: true })).toBeVisible();
    await expect(progress.getByText('Apply state', { exact: true })).toBeVisible();
    expect(reads).toEqual([
      { deviceId: MACHINE, applicationId: null, after: null },
      { deviceId: MACHINE, applicationId: null, after: 'synthetic-next-cursor' },
    ]);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    mkdirSync(FOLDER, { recursive: true });
    await page.screenshot({ path: `${FOLDER}${mode.folder}-recovered.png` });
    await page.reload();
    await expect(page.getByText(FIRST, { exact: true })).toBeVisible();
    expect(reads).toHaveLength(3);
  });
}
