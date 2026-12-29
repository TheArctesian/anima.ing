import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { getOperationAST, Kind, parse, visit } from 'graphql';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../shots';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE } from '../threads/scenario';

const SHOTS = fileURLToPath(new URL('../../../gallery-shots/code-shell/h57/', import.meta.url));
const DEVICE = '0190a000-0000-7000-8002-000000000091';
const MOSAIC = '0190a000-0000-7000-8002-0000000000a1';
const NOTES = '0190a000-0000-7000-8002-0000000000a2';
const AT = '2026-12-11T20:00:00Z';

function container<T extends { id: string; name: string }>(change: T) {
  return {
    actionsAvailable: false, image: 'example.invalid/web:1', state: 'RUNNING', status: 'Up',
    health: 'NONE', ports: [], createdAt: null, composeService: null, composeWorkingDir: null,
    composeFiles: [], composeProjectState: 'RUNNING', composeAdopted: null,
    composeAdoptedWorkingDir: null, composeAdoptedFiles: [],
    ...change,
  };
}

const rows = [
  container({ id: 'a'.repeat(64), managedApplicationId: MOSAIC, name: 'mosaic-web', composeProject: 'mosaic',
    ports: ['0.0.0.0:8080->80/tcp', '9000/tcp'], usage: { at: AT, cpuPercent: 127.5, memoryBytes: 512 * 1024 ** 2, memoryLimitBytes: 1024 ** 3 } }),
  container({ id: 'b'.repeat(64), managedApplicationId: MOSAIC, name: 'mosaic-db', composeProject: 'mosaic',
    usage: { at: AT, cpuPercent: 0, memoryBytes: 512 * 1024 ** 2, memoryLimitBytes: null } }),
  container({ id: 'c'.repeat(64), managedApplicationId: NOTES, name: 'notes-web', composeProject: 'notes',
    usage: { at: AT, cpuPercent: 5, memoryBytes: 256 * 1024 ** 2, memoryLimitBytes: null } }),
  container({ id: 'd'.repeat(64), managedApplicationId: NOTES, name: 'notes-db', composeProject: 'notes', usage: null }),
  container({ id: 'e'.repeat(64), managedApplicationId: null, name: 'recorder', composeProject: null, usage: null }),
];

function assertUsageSelection(source: string) {
  const document = parse(source);
  const operation = getOperationAST(document);
  expect(operation?.selectionSet.selections.map((root) => root.kind === Kind.FIELD ? root.name.value : root.kind)).toEqual(['containers']);
  const fields: string[] = [];
  visit(document, { Field(node) {
    if (node.name.value !== 'use') return;
    expect(node.alias?.value).toBe('usage');
    fields.push(...node.selectionSet?.selections.map((field) => field.kind === Kind.FIELD ? field.name.value : field.kind) ?? []);
  } });
  expect(fields).toEqual(['cpuPercent', 'memoryBytes', 'memoryLimitBytes', 'at']);
  expect(source).not.toContain('containerDetail');
}

async function fixtures(page: Page) {
  const hub = await installSyntheticHub(page.context(), {});
  await hub.signIn();
  const traffic = { inventory: 0, usage: 0, inspect: 0 };
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: { deviceId?: string; containerId?: string } };
    const reply = (data: Record<string, unknown>) => route.fulfill({ json: { data } });
    switch (getOperationAST(parse(query))?.name?.value) {
      case 'HostingMachines':
        await reply({ devices: { edges: [{ node: { id: DEVICE, name: 'atlas', status: 'UP', metricsSource: 'DAEMON',
          readings: null, ssh: { enabled: true } } }], pageInfo: { hasNextPage: false, endCursor: null } } });
        break;
      case 'Containers':
        traffic.inventory += 1;
        expect(variables).toEqual({ deviceId: DEVICE });
        visit(parse(query), { Field(node) { expect(node.name.value).not.toBe('use'); } });
        await reply({ containers: rows.map((row) => ({ ...row, usage: undefined })) });
        break;
      case 'ContainersWithUsage':
        traffic.usage += 1;
        expect(variables).toEqual({ deviceId: DEVICE });
        assertUsageSelection(query);
        await reply({ containers: rows });
        break;
      case 'HostingApplies':
        await reply({ applicationApplies: [] });
        break;
      case 'HostingApplicationWork':
        await reply({ applicationWork: { nodes: [], pageInfo: { hasNextPage: false } } });
        break;
      case 'ContainerDetail':
        traffic.inspect += 1;
        expect(variables).toEqual({ deviceId: DEVICE, containerId: rows[0]?.id });
        await reply({ containerDetail: {
          id: rows[0]?.id, name: rows[0]?.name, imageId: 'sha256:fake', image: 'example.invalid/web:1',
          command: [], workingDir: '', user: '', restartPolicy: 'no', state: 'RUNNING', exitCode: 0,
          startedAt: new Date(Date.now() - 3_600_000).toISOString(), finishedAt: null, restartCount: 2,
          healthCheck: null, health: 'NONE', failingStreak: 0, lastHealthRun: null, mounts: [], networks: [],
          labels: [], environmentNames: [], processes: [],
        } });
        break;
      default:
        await route.fallback();
    }
  });
  return traffic;
}

const modes: readonly Mode[] = [
  { width: 1600, theme: 'dark', dyslexic: false, folder: 'wide-dark' },
  { width: 1550, theme: 'light', dyslexic: false, folder: 'desktop-light' },
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
];

async function closeSheetOrCheckDrawer(page: Page, mode: Mode) {
  if (await page.locator('[data-hosting-sheet]').isVisible()) {
    await page.keyboard.press('Escape');
    return;
  }
  if (mode.width < 1500) return;
  const drawer = page.getByRole('button', { name: 'Logs mosaic' });
  const pane = page.getByRole('region', { name: 'Details of mosaic-web' });
  await drawer.press('Enter');
  await expect(pane).toHaveCount(1);
  await expect(page.locator('.drawer').getByRole('region', { name: 'Details of mosaic-web' })).toBeVisible();
  await drawer.press('Escape');
  await expect(pane).toHaveCount(1);
  await expect(drawer).toHaveAttribute('aria-expanded', 'false');
}

for (const mode of modes) {
  test(`H57 exact resource observations at ${mode.width} px`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const traffic = await fixtures(page);
    await page.goto(`${HUB_ORIGIN}/hosting`);
    const mosaic = page.locator(`tr.summary[data-selection-id="${MOSAIC}"]`);
    const notes = page.locator(`tr.summary[data-selection-id="${NOTES}"]`);
    const usage = page.getByRole('button', { name: 'Resource use', exact: true });
    await expect(mosaic).toContainText('mosaic');
    expect(traffic).toEqual({ inventory: 1, usage: 0, inspect: 0 });
    await usage.focus();
    await usage.press('Space');
    await expect(usage).toHaveAttribute('aria-pressed', 'true');
    await expect(mosaic).toContainText('127.5 %');
    await expect(mosaic).toContainText('1.0 GiB');
    await expect(notes).toContainText('1 of 2 readings');
    await expect(page.getByRole('rowheader', { name: /recorder/ })).toContainText('No current reading');
    await mosaic.getByRole('button', { name: 'mosaic on atlas', exact: true }).click();
    const web = page.getByRole('rowheader', { name: /^mosaic-web/ });
    await expect(web).toContainText('0.0.0.0:8080->80/tcp');
    await expect(web).not.toContainText('9000/tcp');
    await expect(page.getByRole('rowheader', { name: /^mosaic-db/ })).toContainText('0 %');
    expect(traffic).toEqual({ inventory: 1, usage: 1, inspect: 0 });

    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    await page.evaluate(() => document.fonts.ready);
    await mosaic.evaluate((row) => { row.scrollIntoView({ block: 'center' }); });
    mkdirSync(SHOTS, { recursive: true });
    await page.screenshot({ animations: 'disabled', path: `${SHOTS}${mode.folder}.png` });

    const port = web.getByText('0.0.0.0:8080->80/tcp', { exact: true });
    await port.evaluate((element) => { element.scrollIntoView({ block: 'center' }); });
    await expect(port).toBeInViewport();
    await page.screenshot({ animations: 'disabled', path: `${SHOTS}${mode.folder}-member.png` });

    await page.getByRole('button', { name: 'Details of mosaic-web' }).click();
    const detail = page.getByRole('region', { name: 'Details of mosaic-web' });
    await expect(detail.getByRole('heading', { name: 'Details of mosaic-web' })).toBeVisible();
    await expect(detail.locator('dt').filter({ hasText: /^Started$/ }).locator('+ dd')).not.toHaveText('Never');
    await expect(detail.locator('dt').filter({ hasText: /^Uptime at read$/ }).locator('+ dd')).toHaveText('60 min');
    await expect(detail.locator('dt').filter({ hasText: /^Restarts$/ }).locator('+ dd')).toHaveText('2');
    const fits = await detail.evaluate((panel) => panel.scrollWidth <= panel.clientWidth);
    expect(fits).toBe(true);
    await detail.scrollIntoViewIfNeeded();
    await page.screenshot({ animations: 'disabled', path: `${SHOTS}${mode.folder}-uptime.png` });
    expect(traffic).toEqual({ inventory: 1, usage: 1, inspect: 1 });

    await closeSheetOrCheckDrawer(page, mode);
    await usage.click();
    await expect(usage).toHaveAttribute('aria-pressed', 'false');
    await expect(mosaic).not.toContainText('127.5 %');
    expect(traffic).toEqual({ inventory: 1, usage: 1, inspect: 1 });
    const inventoryToolbar = page.getByRole('toolbar', { name: /^Find an application/ });
    await inventoryToolbar.getByRole('button', { name: 'Refresh', exact: true }).click();
    await expect.poll(() => traffic.inventory).toBe(2);
    await expect(mosaic).toContainText('mosaic');
    await expect(mosaic).not.toContainText('127.5 %');
    expect(traffic).toEqual({ inventory: 2, usage: 1, inspect: 1 });
  });
}

for (const mode of modes) {
  test(`H163 application inspector, detail and containers at ${mode.width} px`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const traffic = await fixtures(page);
    await page.goto(`${HUB_ORIGIN}/hosting`);
    await page.getByRole('button', { name: 'mosaic on atlas', exact: true }).press('Enter');
    await page.getByRole('button', { name: 'Full details' }).press('Enter');
    await expect(page.getByRole('button', { name: 'Overview', exact: true })).toHaveAttribute('aria-pressed', 'true');
    await page.evaluate(() => document.fonts.ready);
    mkdirSync(SHOTS, { recursive: true });
    await page.screenshot({ animations: 'disabled', path: `${SHOTS}${mode.folder}-full.png` });
    await page.getByRole('button', { name: 'Next', exact: true }).press('Enter');
    await expect(page.getByRole('heading', { name: 'notes', exact: true })).toBeVisible();
    await page.getByRole('button', { name: 'Logs', exact: true }).press('Enter');
    await expect(page.getByRole('button', { name: 'Read log for notes-db' })).toBeVisible();
    await page.getByRole('button', { name: 'Previous', exact: true }).press('Enter');
    await expect(page.getByRole('button', { name: 'Overview', exact: true })).toHaveAttribute('aria-pressed', 'true');
    await page.getByRole('button', { name: 'Back to list', exact: true }).press('Enter');
    if (await page.locator('[data-hosting-sheet]').isVisible()) await page.keyboard.press('Escape');
    else await page.getByRole('button', { name: 'Close inspector' }).click();
    await page.getByText('Containers', { exact: true }).first().click();
    await page.getByRole('button', { name: 'mosaic-web on atlas', exact: true }).press('Enter');
    await expect(page.getByRole('button', { name: 'Details of mosaic-web' })).toBeVisible();
    await page.screenshot({ animations: 'disabled', path: `${SHOTS}${mode.folder}-containers.png` });
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    expect(traffic).toEqual({ inventory: 1, usage: 0, inspect: 0 });
  });
}

async function checkColumns(page: Page) {
  const table = page.getByRole('table', { name: 'Applications across machines' });
  const right = await table.evaluate(node => node.getBoundingClientRect().right);
  const last = table.getByRole('columnheader', { name: 'Route', exact: true });
  expect(await last.evaluate(node => node.getBoundingClientRect().right)).toBeCloseTo(right, 0);
}

for (const mode of [
  { width: 800, theme: 'dark', dyslexic: false, folder: 'compact-dark' },
  { width: 800, theme: 'light', dyslexic: true, folder: 'compact-light' },
] satisfies readonly Mode[]) {
  test.describe(`DS-08 Hosting at ${mode.width} px, ${mode.theme}`, () => {
    test.use({ viewport: { width: mode.width, height: HEIGHT }, colorScheme: mode.theme });
    test.beforeEach(async ({ page }) => {
      await page.context().addInitScript((settings) => {
        for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
      }, storedSettings(mode));
      mkdirSync(SHOTS, { recursive: true });
    });

    test('a machine warning spans the fleet table', async ({ page }) => {
      const hub = await installSyntheticHub(page.context(), {});
      await hub.signIn();
      await page.goto(`${HUB_ORIGIN}/hosting`);
      const table = page.getByRole('table', { name: 'Applications across machines' });
      const header = table.getByRole('rowgroup').locator('th').filter({ hasText: 'Docker was not read' });
      await expect(header).toBeVisible();
      await page.evaluate(() => document.fonts.ready);
      await table.screenshot({ path: `${SHOTS}${mode.folder}-warning.png` });
      await checkColumns(page);
      const width = await table.evaluate(node => node.getBoundingClientRect().width);
      expect(await header.evaluate(node => node.getBoundingClientRect().width)).toBeCloseTo(width, 0);
    });

    test('resource readings stay visible beside the open sidebar', async ({ page }) => {
      const traffic = await fixtures(page);
      await page.goto(`${HUB_ORIGIN}/hosting`);
      const table = page.getByRole('table', { name: 'Applications across machines' });
      const mosaic = table.locator(`tr.summary[data-selection-id="${MOSAIC}"]`);
      const usage = page.getByRole('button', { name: 'Resource use', exact: true });
      await expect(mosaic).toBeVisible();
      await usage.focus();
      await usage.press('Space');
      await expect(usage).toHaveAttribute('aria-pressed', 'true');
      await expect(mosaic).toContainText('127.5 %');
      await page.evaluate(() => document.fonts.ready);
      await table.screenshot({ path: `${SHOTS}${mode.folder}-readings.png` });
      await checkColumns(page);
      const group = table.locator('tbody').filter({ has: page.getByRole('button', { name: 'mosaic on atlas', exact: true }) });
      await expect(group.getByText('127.5 %', { exact: true }).filter({ visible: true })).toBeVisible();
      await expect(group.getByText('1.0 GiB', { exact: true }).filter({ visible: true })).toBeVisible();
      await expect(table.getByText('1 of 2 readings').filter({ visible: true })).toHaveCount(2);
      expect(await table.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
      await usage.press('Space');
      await expect(mosaic).not.toContainText('127.5 %');
      expect(traffic).toEqual({ inventory: 1, usage: 1, inspect: 0 });
    });
  });
}
