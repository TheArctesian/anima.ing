import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Locator, type Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import inventory from '../../../../../crates/anima-cli/tests/it/containers/applications.json' with { type: 'json' };
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { HEIGHT, storedSettings, type Mode } from '../shots';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE } from '../threads/scenario';

const FOLDER = fileURLToPath(new URL('../../../gallery-shots/code-shell/h78/', import.meta.url));
const ROW_FOLDER = fileURLToPath(new URL('../../../gallery-shots/code-shell/hosting-container-row/', import.meta.url));
const LONG_IMAGE = `registry.example.invalid/hosting/standalone/very-long-container-image@sha256:${'5'.repeat(64)}`;
const ADOPTED_FOLDER = fileURLToPath(new URL('../../../gallery-shots/code-shell/h90/', import.meta.url));
const adoptedReceipt = { id: 'paper-stop', deviceId: inventory.readable.id, project: 'paper', action: 'STOP', pull: false, state: 'finishing', reason: null, health: null };
const rollback = { id: 'back-1', kind: 'BACK', state: 'DONE', queuedAt: '2026-12-11T12:00:00Z', endedAt: '2026-12-11T12:02:00Z', reason: null, actorName: 'Sam' };
const refusal = 'Docker was not read: this machine has no SSH credential.';
function containers() {
  return inventory.containers.map((member) => ({
    ...member,
    image: member.composeProject === null ? LONG_IMAGE : 'example.invalid/mosaic:1', actionsAvailable: true, status: '', ports: [], createdAt: null,
    composeService: null, composeWorkingDir: null, composeFiles: [],
    composeAdopted: false, composeAdoptedWorkingDir: null, composeAdoptedFiles: [],
  }));
}
interface AdoptedFixture { stopped: boolean }
async function injectInventory(page: Page, adopted?: AdoptedFixture): Promise<void> {
  const hub = await installSyntheticHub(page.context(), {});
  await hub.signIn();
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const request = route.request().postDataJSON() as { query: string; variables: { deviceId?: string; applicationId?: string } };
    const name = getOperationAST(parse(request.query))?.name?.value;
    const device = request.variables.deviceId;
    switch (name) {
      case 'HostingMachines':
        await route.fulfill({ json: { data: { devices: {
          edges: [inventory.readable, inventory.denied].map((machine) => ({
            node: { ...machine, status: 'UP', metricsSource: 'DAEMON', readings: null, ssh: { enabled: true } },
          })),
          pageInfo: { hasNextPage: false, endCursor: null },
        } } } });
        break;
      case 'Containers':
        await route.fulfill({ json: device === inventory.readable.id
          ? { data: { containers: adopted === undefined ? containers() : adoptedInventory(adopted) } }
          : { data: null, errors: [{ message: refusal, extensions: { code: 'CONFLICT' } }] },
        });
        break;
      case 'HostingApplies':
        await route.fulfill({ json: { data: { applicationApplies: [] } } });
        break;
      case 'HostingApplicationWork':
        expect([inventory.managed, inventory.other]).toContain(request.variables.applicationId);
        await route.fulfill({ json: { data: { applicationWork: {
          nodes: request.variables.applicationId === inventory.managed ? [rollback] : [], pageInfo: { hasNextPage: false },
        } } } });
        break;
      default:
        await route.fallback();
    }
  });
}

function adoptedInventory({ stopped }: AdoptedFixture) {
  const rows = containers();
  const seed = rows[0];
  if (seed === undefined) throw new Error('The synthetic inventory needs a template row.');
  return [...rows, { ...seed, id: 'e'.repeat(64), name: 'paper-web', managedApplicationId: null,
    composeProject: 'paper', state: stopped ? 'EXITED' : 'RUNNING', composeProjectState: stopped ? 'STOPPED' : 'RUNNING',
    health: stopped ? 'NONE' : 'HEALTHY', composeAdopted: true }];
}

async function scriptAdoptedAction(page: Page, adopted: AdoptedFixture): Promise<{ reads: string[]; queues: unknown[] }> {
  const reads: string[] = [];
  const queues: unknown[] = [];
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const request = route.request().postDataJSON() as { query: string; variables: { id?: string; input?: unknown } };
    const operation = getOperationAST(parse(request.query))?.name?.value;
    if (operation === 'HostingQueueAdoptedApply') {
      queues.push(request.variables.input);
      await route.fulfill({ json: { data: { queueAdoptedApply: adoptedReceipt } } });
    } else if (operation === 'HostingAdoptedApplyStatus') {
      const id = request.variables.id;
      expect(id).toBe(adoptedReceipt.id);
      reads.push(id ?? '');
      adopted.stopped = reads.length > 1;
      const json = reads.length === 1
        ? { data: null, errors: [{ message: 'This receipt cannot be read yet.', extensions: { code: 'UNAVAILABLE' } }] }
        : { data: { adoptedApply: { ...adoptedReceipt, state: 'done', health: 'not_waited' } } };
      await route.fulfill({ json });
    } else {
      await route.fallback();
    }
  });
  return { reads, queues };
}

async function checkAttentionLayout(concerns: Locator, mode: Mode): Promise<void> {
  await concerns.page().evaluate(() => document.fonts.ready);
  mkdirSync(FOLDER, { recursive: true });
  await concerns.evaluate((list) => { list.scrollIntoView({ block: 'center' }); });
  await concerns.screenshot({ path: `${FOLDER}${mode.folder}-attention.png` });
  const partial = concerns.getByText('Partly running', { exact: true });
  await expect(partial.first()).toBeVisible();
  const lineCounts = await partial.evaluateAll((labels) => labels.map((label) => {
    const range = document.createRange();
    range.selectNodeContents(label);
    return range.getClientRects().length;
  }));
  expect(Math.max(...lineCounts)).toBe(1);
}

const cases: readonly Mode[] = [
  { width: 1280, theme: 'dark', dyslexic: false, folder: 'desktop-dark' },
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
];

for (const mode of [
  ...cases,
  { width: 320, theme: 'dark', dyslexic: false, folder: 'narrow-dark' },
] satisfies readonly Mode[]) {
  test(`H78 Applications inventory at ${mode.width} px, ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    await injectInventory(page);
    await page.goto(`${HUB_ORIGIN}/hosting`);
    const managed = page.locator(`tr.summary[data-selection-id="${inventory.managed}"]`);
    await expect(managed).toBeVisible();
    await expect(page.locator('tr.summary[data-selection-id="project:mosaic"]')).toContainText('Paused');
    await expect(page.getByRole('table').getByText(refusal, { exact: true })).toBeVisible();
    await page.locator('summary').filter({ hasText: /issues? needs? your attention/ }).click();
    const concerns = page.getByRole('list', { name: 'What needs you' });
    await checkAttentionLayout(concerns, mode);
    const show = (label: string) => concerns.getByRole('listitem').filter({ hasText: label }).getByRole('button', { name: 'Show' });
    const row = (id: string) => page.locator(`tr.summary[data-selection-id="${id}"]`);
    const standalone = inventory.containers.find((member) => member.name === 'mosaic');
    if (standalone === undefined) throw new Error('The synthetic inventory needs a standalone mosaic container.');
    await show('mosaic on atlas · Container').click();
    const selected = row(`container:${standalone.id}`).getByRole('button', { name: 'mosaic on atlas', exact: true });
    await expect(selected).toBeFocused();
    await expect(selected).toHaveAttribute('aria-expanded', 'true');
    const controls = page.locator(`tr.container-row[data-selection-id="container:${standalone.id}"]`);
    await expect(controls.getByRole('button', { name: 'Details of mosaic', exact: true })).toBeVisible();
    for (const [label, selection] of [
      ['mosaic on atlas · Compose project', 'project:mosaic'],
      [`mosaic on atlas · Managed …${inventory.other.slice(-8)}`, inventory.other],
    ] as const) {
      const toggle = row(selection).getByRole('button', { name: 'mosaic on atlas', exact: true });
      await show(label).click();
      await expect(toggle).toBeFocused();
      await expect(toggle).toHaveAttribute('aria-expanded', 'true');
      await toggle.press('Space');
      await expect(toggle).toHaveAttribute('aria-expanded', 'false');
    }
    const open = managed.getByRole('button', { name: 'mosaic on atlas', exact: true });
    await show(`mosaic on atlas · Managed …${inventory.managed.slice(-8)}`).click();
    await expect(open).toBeFocused();
    await expect(open).toHaveAttribute('aria-expanded', 'true');
    await expect(page.locator(`tr[data-selection-id="${inventory.managed}"]`).getByText('1 of 2 running', { exact: true })).toBeVisible();
    await checkManagedLayout(page);
    await expect(page.getByText(inventory.managed, { exact: true })).toBeVisible();
    const history = page.getByRole('listitem').filter({ hasText: 'Back to earlier images' });
    await expect(history).toContainText('by Sam');
    await history.screenshot({ path: `${FOLDER}${mode.folder}-rollback.png` });
    await expect(page.getByRole('rowheader', { name: /mosaic-db/ })).toBeVisible();
    await expect(page.getByRole('rowheader', { name: /mosaic-web/ })).toBeVisible();
    const fits = await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);
    expect(fits).toBe(true);
    await page.evaluate(() => document.fonts.ready);
    await page.evaluate(() => window.scrollTo(0, 0));
    await page.screenshot({ path: `${FOLDER}${mode.folder}.png` });
    if (mode.width === 390) {
      await managed.evaluate((row) => { row.scrollIntoView({ block: 'center' }); });
      await page.screenshot({ path: `${FOLDER}phone-light-detail.png` });
    }
  });
}

async function checkManagedLayout(page: Page): Promise<void> {
  const expanded = page.locator('tr.details').filter({ has: page.locator('tr.run-summary') });
  await expect(expanded.locator('.context')).toContainText('atlas');
  await expect(expanded.locator('tr.run-summary')).toHaveCount(1);
  await expect(expanded.getByRole('button', { name: 'mosaic on atlas', exact: true })).toHaveCount(0);
}

async function checkStandaloneLayout(row: Locator): Promise<void> {
  await expect(row.getByText(LONG_IMAGE, { exact: true })).toBeVisible();
  const actions = ['Details of mosaic', 'Log of mosaic', 'Ports and networks for mosaic', 'Actions for mosaic'];
  for (const action of actions) await row.getByRole('button', { name: action, exact: true }).click({ trial: true });
  const image = row.getByText(LONG_IMAGE, { exact: true });
  const layout = await image.evaluate((element) => {
    const row = element.closest('tr');
    if (row === null) throw new Error('The image must be in the container row.');
    const range = document.createRange();
    range.selectNodeContents(element);
    const lines = Array.from(range.getClientRects());
    const rowRect = row.getBoundingClientRect();
    const controls = Array.from(row.querySelectorAll('.action button'), (action) => action.getBoundingClientRect());
    return {
      lines: lines.length,
      fits: lines.every((line) => line.left >= rowRect.left && line.right <= rowRect.right),
      overlapping: lines.some((line) => controls.some((action) =>
        line.left < action.right && line.right > action.left && line.top < action.bottom && line.bottom > action.top,
      )),
    };
  });
  expect(layout.lines).toBeGreaterThan(1);
  expect(layout.lines).toBeLessThanOrEqual(7);
  expect(layout.fits).toBe(true);
  expect(layout.overlapping).toBe(false);
}

for (const mode of [
  { width: 390, theme: 'light', dyslexic: false, folder: 'phone-light' },
  { width: 820, theme: 'dark', dyslexic: false, folder: 'blend-dark' },
] satisfies readonly Mode[]) {
  test(`Hosting long standalone image and row controls at ${mode.width} px`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    await injectInventory(page);
    await page.goto(`${HUB_ORIGIN}/hosting`);
    const standalone = inventory.containers.find((member) => member.composeProject === null);
    if (standalone === undefined) throw new Error('The synthetic inventory needs a standalone container.');
    const summary = page.locator(`tr.summary[data-selection-id="container:${standalone.id}"]`);
    await summary.getByRole('button', { name: 'mosaic on atlas', exact: true }).click();
    const row = page.locator(`tr.container-row[data-selection-id="container:${standalone.id}"]`);
    await expect(page.locator('tr.summary[data-selection-id="project:mosaic"]')).toBeVisible();
    await checkStandaloneLayout(row);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    const details = row.getByRole('button', { name: 'Details of mosaic', exact: true });
    await details.focus();
    await page.keyboard.press('Tab');
    await expect(row.getByRole('button', { name: 'Log of mosaic', exact: true })).toBeFocused();
    await page.keyboard.press('Shift+Tab');
    await expect(details).toBeFocused();
    await row.evaluate((element) => { element.scrollIntoView({ block: 'center' }); });
    await page.evaluate(() => document.fonts.ready);
    mkdirSync(ROW_FOLDER, { recursive: true });
    await page.screenshot({ animations: 'disabled', path: `${ROW_FOLDER}${mode.folder}.png` });
  });
}

for (const mode of [
  ...cases,
  { width: 320, theme: 'dark', dyslexic: false, folder: 'narrow-dark' },
  { width: 1440, theme: 'light', dyslexic: false, folder: 'desktop-light' },
] satisfies readonly Mode[]) {
  test(`H90 adopted Stop receipt at ${mode.width} px, ${mode.theme}`, async ({ page }) => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'Launch the synthetic desktop gallery explicitly.');
    await page.setViewportSize({ width: mode.width, height: HEIGHT });
    await page.emulateMedia({ colorScheme: mode.theme });
    await page.context().addInitScript((settings) => {
      for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
    }, storedSettings(mode));
    await installDesktopShell(page.context(), EVERY_STATE);
    const adopted = { stopped: false };
    await injectInventory(page, adopted);
    const { reads, queues } = await scriptAdoptedAction(page, adopted);
    await page.goto(`${HUB_ORIGIN}/hosting`);

    const paper = page.locator('tr.summary[data-selection-id="project:paper"]');
    await paper.getByRole('button', { name: 'paper on atlas', exact: true }).press('Enter');
    const detail = page.locator('div.adopted').filter({ has: page.getByRole('group', { name: 'Actions for paper' }) });
    await expect(detail.getByText('Adopted at the machine')).toBeVisible();
    await detail.getByRole('button', { name: 'Stop', exact: true }).press('Enter');
    await expect(detail.getByRole('status')).toHaveText('Confirming that the stack stopped.');
    await detail.getByRole('button', { name: 'Read status', exact: true }).press('Enter');
    await expect(detail.getByRole('alert')).toHaveText('The result of the action is unavailable. Read the same receipt again.');
    await expect(detail.getByText(adoptedReceipt.id, { exact: true })).toBeVisible();
    await expect(detail.getByRole('status')).toHaveCount(0);
    await expect(detail.getByText('Last reported stage · finishing')).toBeVisible();
    await expect(detail.getByText('Observed on atlas · Running')).toBeVisible();
    expect(await detail.evaluate((node) => node.scrollWidth <= node.clientWidth)).toBe(true);
    await page.evaluate(() => document.fonts.ready);
    const standalone = inventory.containers.find((member) => member.composeProject === null);
    if (standalone === undefined) throw new Error('The synthetic inventory needs a standalone container.');
    const summary = page.locator(`tr.summary[data-selection-id="container:${standalone.id}"]`);
    await summary.getByRole('button', { name: 'mosaic on atlas', exact: true }).click();
    const row = page.locator(`tr.container-row[data-selection-id="container:${standalone.id}"]`);
    const image = row.getByText(LONG_IMAGE, { exact: true });
    await expect.poll(() => image.evaluate((label) => {
      const cell = label.closest('th')?.getBoundingClientRect();
      const badge = label.parentElement?.querySelector('.mark');
      if (!cell || !badge) return false;
      const text = document.createRange();
      text.selectNodeContents(label);
      const badgeText = document.createRange();
      badgeText.selectNodeContents(badge);
      return [...text.getClientRects()].every((part) => part.right <= cell.right)
        && badgeText.getClientRects().length === 1;
    })).toBe(true);
    mkdirSync(ADOPTED_FOLDER, { recursive: true });
    await detail.evaluate((panel) => { panel.scrollIntoView({ block: 'center' }); });
    await page.screenshot({ animations: 'disabled', path: `${ADOPTED_FOLDER}${mode.folder}-retry.png` });

    await detail.getByRole('button', { name: 'Read status again', exact: true }).press('Enter');
    await expect(detail.getByRole('status')).toHaveText('Stopped. Anima did not wait for its health.');
    await expect(detail.getByRole('status')).toBeFocused();
    await expect(paper.getByText('Stopped', { exact: true })).toBeVisible();
    await detail.evaluate((panel) => { panel.scrollIntoView({ block: 'center' }); });
    expect(reads).toEqual([adoptedReceipt.id, adoptedReceipt.id]);
    expect(queues).toEqual([{ deviceId: inventory.readable.id, project: 'paper', action: 'STOP', pull: false }]);
    await page.screenshot({ animations: 'disabled', path: `${ADOPTED_FOLDER}${mode.folder}-result.png` });
  });
}
