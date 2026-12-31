import type { Locator, Page } from '@playwright/test';
import { FIXTURE_PROJECTS } from '../../../../src/lib/projects/projects.fixture';
import { expect, test } from '../../../test-hub';
import { expectPhoneFrame, IPHONE } from '../../../gallery/code-phone/phone-frame';
import { onOperations } from '../../../gallery/steps';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';

test.use({
  timezoneId: 'UTC',
  hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, { fixtures: loaded => ({ ...loaded, extensionsOn: ['projects'] }) });
    await hub.signIn();
    await use(hub);
  },
});

const build = {
  id: '0190a000-0000-7000-8002-000000000093', projectId: 'p1', attempt: 2, type: 'build', state: 'DONE',
  createdAt: '2026-02-27T12:00:00Z', endedAt: '2026-02-27T12:05:00Z', repository: 'acme/acme-site',
  build: { recipe: 'source_image_v1', commit: 'ab'.repeat(20), target: 'linux-x86_64' },
};

async function buildHistory(page: Page) {
  const reads: string[] = [];
  const writes: string[] = [];
  await onOperations(page, ['QueueProjectSourceBuild', 'QueueProjectDesktopBuild', 'SetProjectBuildPin'], route => {
    writes.push(route.request().method());
    return route.abort();
  });
  await onOperations(page, ['Project', 'ProjectPlain'], route => route.fulfill({ json: { data: { project: FIXTURE_PROJECTS[0] } } }));
  await onOperations(page, ['ProjectBuildPlacement'], route =>
    route.fulfill({ json: { data: { projectBuildPlacement: { pinned: null, candidates: [] } } } }));
  await onOperations(page, ['ProjectBuildList'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { project: string } };
    const nodes = variables.project === build.projectId ? [build] : [];
    return route.fulfill({ json: { data: { jobs: { nodes, pageInfo: { hasNextPage: false, endCursor: null } } } } });
  });
  await onOperations(page, ['ProjectBuildLog'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { id: string } };
    reads.push(variables.id);
    const job = { ...build, attempt: reads.length === 1 ? 1 : 2 };
    const log = reads.length === 1 ? 'Stale job log' : 'Image created.';
    return route.fulfill({ json: { data: { job: { job, log } } } });
  });
  // Keep the command entirely inside this synthetic page, including the simulated clipboard failure.
  await page.addInitScript(() => {
    let denied = true;
    Object.defineProperty(navigator, 'clipboard', { value: {
      writeText: async (value: string) => {
        if (denied) {
          denied = false;
          throw new Error('Clipboard unavailable');
        }
        sessionStorage.setItem('inspection-copy', value);
      },
    } });
  });
  return { reads, writes };
}

async function open(page: Page, path: string, theme: string) {
  await page.clock.setFixedTime(new Date('2026-02-28T12:00:00Z'));
  await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
  await page.goto(path);
  await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
  await page.evaluate(() => document.fonts.ready);
}

async function capture(target: Locator, name: string) {
  await target.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(target).toBeInViewport({ ratio: 1 });
  expect(await target.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
  await target.page().screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function press(control: Locator, phone: boolean) {
  if (phone) await control.tap();
  else await control.press('Enter');
}

function tabKey() {
  return test.info().project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
}

async function copyCommand(panel: Locator, row: Locator, phone: boolean) {
  const page = panel.page();
  const command = 'anima project build inspect-image ' + build.id + ' 2';
  const copy = panel.getByRole('button', { name: 'Copy command' });
  await expect(panel).toContainText('The source commit remains unverified.');
  await expect(panel).toContainText('Publishing to a private registry needs separate confirmation.');
  await expect(panel.getByRole('group', { name: 'Anima CLI' }).locator('code')).toHaveText(command);
  if (!phone) {
    await row.focus();
    await page.keyboard.press(tabKey());
    await expect(copy).toBeFocused();
    await expect(copy).toHaveCSS('outline-style', 'solid');
    await expect(copy).not.toHaveCSS('outline-width', '0px');
  }
  const clipboard = () => page.evaluate(() => sessionStorage.getItem('inspection-copy'));
  await press(copy, phone);
  await expect(panel.getByRole('status')).toHaveText('Could not copy. Select the text and copy it.');
  expect(await clipboard()).toBeNull();
  await capture(panel, 'copy-refused');
  await press(copy, phone);
  await expect(panel.getByRole('status')).toHaveText('Copied.');
  expect(await clipboard()).toBe(command);
  await capture(panel, 'copied');
}

async function noCommits(page: Page) {
  const days = Array.from({ length: 28 }, (_, i) => ({
    date: new Date(Date.UTC(2026, 1, i + 1)).toISOString().slice(0, 10), count: 0,
  }));
  const connection = { activity: { partial: false, days }, edges: [], pageInfo: { hasNextPage: false },
    read: { at: '2026-02-28T12:00:00Z', stale: false } };
  await onOperations(page, ['ProjectActivity'], route =>
    route.fulfill({ json: { data: { a: connection, b: connection, c: connection, d: connection } } }));
}

async function inspectProject(page: Page, name: string) {
  const tile = page.locator('.tile').getByRole('link', { name, exact: true });
  await tile.focus();
  await page.keyboard.press('Shift+' + tabKey());
  await page.keyboard.press(tabKey());
  await expect(tile).toBeFocused();
  const details = page.getByRole('complementary', { name: 'Project details' });
  await expect(details.getByRole('heading', { name, exact: true })).toBeVisible();
  await expect(details.getByText('example/' + name, { exact: true })).toBeVisible();
  await expect(details.getByText('Default branch · main')).toBeVisible();
  await expect(details.getByText('No commits recorded')).toBeVisible();
  await expect(details.getByRole('link', { name: /Open Git log/ })).toHaveAttribute('href', '/projects/' + name + '?tab=history');
  return details;
}

for (const theme of ['dark', 'light'] as const) {
  test.describe('Project inspection in ' + theme, () => {
    test.use({ reducedMotion: theme === 'light' ? 'reduce' : 'no-preference', colorScheme: theme });

    test('DS-11: follow keyboard selection in the wide inspector and hide it on narrow screens', async ({ page, hub, watch }) => {
      await page.setViewportSize({ width: 1600, height: 960 });
      await noCommits(page);
      await open(page, '/projects', theme);
      await page.mouse.move(1, 1);
      const full = await inspectProject(page, 'anima');
      await expect(full).toContainText('Devices, sessions and checks.');
      await expect(full).toContainText('Desktop application · Confirmed');
      await expect(full).toContainText('Server · Needs review');
      await capture(full, 'resources');
      const empty = await inspectProject(page, 'scratch');
      await expect(empty).toContainText('No resources reported');
      await expect(empty).not.toContainText('example/anima');
      await capture(empty, 'no-resources');
      await page.setViewportSize({ width: 390, height: 844 });
      await expect(page.locator('aside[aria-label="Project details"]')).toBeHidden();
      await expect(page.locator('.tile').getByRole('link', { name: 'scratch', exact: true })).toBeVisible();
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });

    for (const width of [390, 1280]) {
      const phone = width === 390;
      test.describe('Retained image at ' + width + 'px', () => {
        test.use({ viewport: { width, height: 844 }, hasTouch: phone, ...(phone ? { userAgent: IPHONE } : {}) });

        test('DS-11: withhold a stale inspection, verify the next attempt and recover a refused copy', async ({ page, hub, watch }) => {
          const { reads, writes } = await buildHistory(page);
          await open(page, '/projects/acme-site', theme);
          if (phone) await expectPhoneFrame(page);
          const list = page.getByRole('list', { name: 'Builds of this project' });
          const row = list.getByRole('button', { expanded: false });
          await press(row, phone);
          const inspection = list.getByRole('region', { name: 'Inspect retained image' });
          const stale = list.getByText('Could not confirm this build attempt. Refresh the build history and try again.');
          await expect(stale).toBeVisible();
          await expect(list).not.toContainText('Stale job log');
          await expect(inspection).toHaveCount(0);
          await capture(stale, 'stale-attempt');
          await press(list.getByRole('button', { name: 'Refresh job log' }), phone);
          await expect(stale).toHaveCount(0);
          await expect(list.getByText('Image created.')).toBeVisible();
          const expanded = list.getByRole('button', { expanded: true });
          await copyCommand(inspection, expanded, phone);
          await press(expanded, phone);
          await expect(inspection).toHaveCount(0);
          await expect(row).toBeVisible();
          expect(reads).toEqual([build.id, build.id]);
          expect(writes).toEqual([]);
          expect(hub.recording.foreignRequests).toBe(0);
          expect(watch.pageErrors).toEqual([]);
        });
      });
    }
  });
}
