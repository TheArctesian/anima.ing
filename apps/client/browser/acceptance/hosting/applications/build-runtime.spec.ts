import { activate, capture, ring } from './build-controls';
import type { Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';
import { readings } from '../fixtures/readings';
import { checkAlertContrast } from '../recovery/alert-contrast';

test.use({
  reducedMotion: 'reduce',
  hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, { fixtures: set => ({ ...set, extensionsOn: ['projects'] }) });
    await hub.signIn();
    await use(hub);
  },
});

const projectId = '0190a000-0000-7000-8002-000000000091';
const buildId = '0190a000-0000-7000-8002-000000000092';
const application = '0190a000-0000-7000-8002-0000000000a1';
const commit = 'fa46e1a0'.repeat(5);
const repository = 'garden/mosaic';
const pageInfo = { hasNextPage: false, endCursor: null };

async function history(page: Page) {
  const projects: string[] = [];
  const node = {
    id: projectId, name: 'Mosaic', slug: 'mosaic', resources: [], syncedAt: '2026-12-10T18:00:00Z', subjectKey: 'garden/mosaic',
    repositories: [{
      id: '0190a000-0000-7000-8002-000000000093', fullName: repository, url: 'https://example.invalid/garden/mosaic',
      defaultBranch: 'main', primaryLanguage: 'Rust', private: true, archived: false, fork: false, description: null,
      leftOut: false, gone: false, stars: 0, sizeKib: 256, lastCommitAt: null, commitCount: 12, createdAt: null, preview: null,
    }],
  };
  await onOperations(page, ['Projects'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { leftOut: boolean } };
    const edges = variables.leftOut ? [] : [{ node }];
    return route.fulfill({ json: { data: { projects: { edges, pageInfo, languages: ['Rust'] } } } });
  });
  await onOperations(page, ['ProjectBuildList'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { project: string } };
    projects.push(variables.project);
    const job = {
      id: buildId, projectId, repository, type: 'build', state: 'FAILED', reason: 'BUILD_FAILED', attempt: 2,
      createdAt: '2026-12-11T18:00:00Z', claimedAt: '2026-12-11T18:01:00Z', endedAt: '2026-12-11T18:05:00Z',
      deviceId: DEVICE_IDS.gpuBox, build: { recipe: 'source_image_v1', commit, target: 'linux-x86_64', version: 1 },
    };
    return route.fulfill({ json: { data: { jobs: { nodes: [job], pageInfo } } } });
  });
  return projects;
}

async function inspector(page: Page, phone: boolean) {
  const panel = phone ? page.getByRole('dialog') : page.locator('.workspace aside');
  await expect(panel).toBeVisible();
  if (phone) await expect(panel).toHaveCSS('opacity', '1');
  return panel;
}

async function nextSection(page: Page, phone: boolean, path: string) {
  const panel = await inspector(page, phone);
  await activate(panel.getByRole('button', { name: phone ? 'Close' : 'Close inspector', exact: true }), phone);
  await expect(panel).toBeHidden();
  const navigation = page.getByRole('navigation', { name: 'Hosting sections' });
  if (phone) await navigation.getByRole('combobox', { name: 'Hosting section' }).selectOption(path);
  else await activate(navigation.locator('a[href="' + path + '"]'), phone, true);
  await expect(page).toHaveURL(path);
}

async function inspectFailure(page: Page, phone: boolean) {
  await page.goto('/hosting/projects');
  await expect(page.getByText('1 project loaded', { exact: true })).toBeVisible();
  const source = page.locator('button.columns').filter({ hasText: 'Mosaic' });
  await activate(source, phone);
  const project = await inspector(page, phone);
  await expect(project.getByRole('heading', { name: repository })).toBeVisible();
  await expect(project.getByText(commit.slice(0, 10), { exact: true })).toBeVisible();
  await expect(project.getByText('Failed', { exact: true })).toBeVisible();
  if (!phone) await ring(source);
  await capture(project.getByRole('heading', { name: 'Recent builds' }), 'project-failure');
  await nextSection(page, phone, '/hosting/builds');
  await expect(page.getByRole('combobox', { name: 'Project', exact: true })).toHaveValue(projectId);
  const failed = page.getByRole('button', { name: 'Failed 1', exact: true });
  await activate(failed, phone);
  await expect(failed).toHaveAttribute('aria-pressed', 'true');
  const attempt = page.locator('button.columns').filter({ hasText: commit.slice(0, 8) });
  await activate(attempt, phone);
  const build = await inspector(page, phone);
  await expect(build.getByText('BUILD FAILED', { exact: true })).toBeVisible();
  await expect(build.getByText(buildId, { exact: true })).toBeVisible();
  await expect(build.getByText(commit, { exact: true })).toBeVisible();
  await expect(build.getByText(/This record does not verify/)).toContainText('deployment');
  if (!phone) {
    await ring(attempt);
    await expect(attempt).toHaveAttribute('aria-pressed', 'true');
    const state = attempt.getByText('Failed', { exact: true });
    await expect(state).toBeVisible();
    await checkAlertContrast(state);
  }
  await checkAlertContrast(build.locator('dd[data-tone="down"]'));
  await capture(build.getByRole('heading', { name: 'Build request' }), 'failed-attempt');
  await capture(build.getByRole('heading', { name: 'Artifact evidence' }), 'artifact-warning');
}

async function checkRuntime(page: Page, phone: boolean) {
  await nextSection(page, phone, '/hosting');
  const open = page.getByRole('button', { name: 'mosaic on atlas', exact: true });
  const row = page.locator('tr.summary').filter({ has: open });
  await expect(row).toHaveAttribute('data-selection-id', application);
  await expect(row.locator('.reading [title="Select Resource use to read this value"]')).toHaveCount(2);
  const usage = page.getByRole('button', { name: 'Resource use', exact: true });
  await activate(usage, phone);
  await expect(usage).toHaveAttribute('aria-pressed', 'true');
  await expect(row.locator('[data-label="CPU"]')).toHaveText('127.5 %');
  await expect(row.locator('[data-label="Memory"]')).toHaveText('1.0 GiB');
  if (!phone) await ring(usage);
  await capture(row, 'running-samples');
  await activate(open, phone);
  const panel = await inspector(page, phone);
  const details = panel.getByRole('table', { name: 'Details for mosaic on atlas' });
  await expect(details.getByText('2 of 2 running')).toBeVisible();
  const placement = details.locator('tr.started');
  await expect(placement).toContainText('Selection ID');
  await expect(placement.locator('code')).toHaveText(application);
  await expect(placement).not.toContainText(buildId);
  if (!phone) {
    await ring(open);
    const clearance = await open.evaluate(button => {
      const style = getComputedStyle(button);
      return parseFloat(style.paddingInlineEnd) + parseFloat(style.outlineOffset);
    });
    expect(clearance).toBeGreaterThanOrEqual(2);
  }
  await capture(placement, 'runtime-identity');
}

for (const [width, theme] of [[390, 'dark'], [1440, 'light']] as const) {
  const phone = width === 390;
  test.describe('Build and runtime evidence at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 900 }, hasTouch: phone });
    test('inspect a failed project attempt separately from the running application', async ({ page, hub, watch }) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      const projects = await history(page);
      const samples = await readings(page, 'current');
      await inspectFailure(page, phone);
      expect(projects).toEqual([projectId, projectId]);
      await checkRuntime(page, phone);
      expect(samples()).toBe(1);
      for (const operation of ['QueueProjectSourceBuild', 'QueueProjectDesktopBuild', 'SetProjectBuildPin']) {
        expect(hub.recording.where({ operation })).toHaveLength(0);
      }
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
