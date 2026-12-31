import type { Locator, Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';
import { expect, test } from '../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1440, height: 1000 } });

const createdAt = '2026-11-12T12:00:00Z';
const common = {
  releaseId: 'diagnostic', attempts: 1, queuedAt: createdAt, stateChangedAt: createdAt,
  claimedAt: createdAt, buildingAt: createdAt, uploadingAt: null, publishedAt: null,
  failedAt: null, cancelledAt: null, failureReason: null,
};
const linux = {
  ...common, id: 'linux', target: 'LINUX_X86_64', state: 'FAILED', builderName: 'forge',
  failedAt: createdAt, failureReason: 'The gates failed on forge.',
};
const mac = { ...common, id: 'mac', target: 'DARWIN_UNIVERSAL', state: 'BUILDING', builderName: 'studio' };
const release = {
  id: common.releaseId, version: '2.4.0', createdAt, createdBy: 'owner',
  commit: '0123456789abcdef0123456789abcdef01234567', jobs: [linux, mac],
};
const builders = [
  { id: 'forge', name: 'forge', online: false, platform: { os: 'LINUX', arch: 'X86_64' } },
  { id: 'studio', name: 'studio', online: true, platform: { os: 'MACOS', arch: 'AARCH64' } },
];
const output = [
  { sequence: 3, text: 'error: bundle unavailable' },
  { sequence: 1, text: 'checking bundle' },
  { sequence: 2, text: 'TAURI_PRIVATE_KEY=synthetic-value' },
  { sequence: 3, text: 'error: bundle unavailable' },
  { sequence: 4, text: 'FAIL gates' },
];

// The desktop is a shell fixture. Refuse and record any attempt to change the build queue or enrolment.
async function readOnlyBoard(page: Page) {
  const writes: string[] = [];
  const data: Record<string, unknown> = {
    ReleasePublishing: { releasePublishing: true },
    Builders: { builders },
    Releases: { releases: { edges: [{ node: release }] } },
    NextReleaseVersion: { nextReleaseVersion: '2.4.1' },
  };
  await page.route('**/graphql', async route => {
    const request = route.request().postDataJSON() as { query: string; variables?: { id?: string } };
    const name = getOperationAST(parse(request.query))?.name?.value ?? '';
    if (/^(CreateRelease|CancelBuildJob|EnrolBuilder|RevokeBuilder|ClaimBuildJob|ReportBuildJob|ReportBuildUploaded|BuildUploadUrls)$/.test(name)) {
      writes.push(name);
      return route.fulfill({ json: { errors: [{ message: 'Read-only fixture' }] } });
    }
    if (name === 'BuildJobLog') {
      const buildJobLog = request.variables?.id === linux.id ? output : [{ sequence: 1, text: 'Bundling for macOS' }];
      return route.fulfill({ json: { data: { buildJobLog } } });
    }
    if (Object.hasOwn(data, name)) return route.fulfill({ json: { data: data[name] } });
    return route.fallback();
  });
  return writes;
}

async function capture(area: Locator, name: string) {
  await area.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function visibleFocus(target: Locator) {
  await expect(target).toBeFocused();
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect(target).toHaveCSS('outline-style', 'solid');
  await expect(target).not.toHaveCSS('outline-width', '0px');
}

async function activateFrom(from: Locator, target: Locator, backward = false) {
  const option = test.info().project.name === 'webkit' && process.platform === 'darwin';
  const key = (option ? 'Alt+' : '') + (backward ? 'Shift+Tab' : 'Tab');
  await from.focus();
  await from.page().keyboard.press(key);
  await visibleFocus(target);
  await from.page().keyboard.press('Enter');
  await visibleFocus(target);
}

async function invalidDraft(page: Page) {
  await page.goto('/builds');
  await page.locator('summary').filter({ hasText: 'New release' }).press('Enter');
  const form = page.getByRole('form', { name: 'Release form' });
  const version = form.getByRole('textbox', { name: 'Version' });
  const commit = form.getByRole('textbox', { name: 'Commit' });
  await expect(version).toHaveValue('2.4.1');
  await version.fill('2.4');
  await commit.fill('bad-draft');
  const targets = form.getByRole('group', { name: 'Targets' });
  await expect(targets.getByRole('checkbox')).toHaveCount(3);
  for (const name of ['linux-x86_64', 'darwin-universal', 'windows-x86_64']) {
    const target = targets.getByRole('checkbox', { name });
    await expect(target).toBeChecked();
    await target.press('Space');
    await expect(target).not.toBeChecked();
  }
  const lastTarget = targets.getByRole('checkbox', { name: 'windows-x86_64' });
  const details = page.locator('details').filter({ has: form });
  const submit = form.getByRole('button', { name: 'Release 2.4', exact: true });
  await activateFrom(lastTarget, submit);
  await expect(version).toHaveAttribute('aria-invalid', 'true');
  await expect(version).toHaveAccessibleDescription('A version is three numbers with dots between, such as 0.1.12.');
  await expect(commit).toHaveAttribute('aria-invalid', 'true');
  await expect(commit).toHaveAccessibleDescription('Full commit on main: 40 hex digits. A commit is 40 hex digits.');
  await expect(targets.getByRole('status')).toHaveText('Select at least one target.');
  await visibleFocus(submit);
  await capture(details, 'invalid-draft');
  await version.fill('2.4.1');
  await targets.getByRole('checkbox', { name: 'darwin-universal' }).press('Space');
  const corrected = form.getByRole('button', { name: 'Release 2.4.1' });
  await activateFrom(lastTarget, corrected);
  await expect(version).not.toHaveAttribute('aria-invalid', 'true');
  await expect(targets.getByRole('status')).toBeEmpty();
  await expect(commit).toHaveValue('bad-draft');
  await expect(commit).toHaveAttribute('aria-invalid', 'true');
  await visibleFocus(corrected);
  await capture(details, 'commit-still-invalid');
}

async function diagnosticLog(page: Page) {
  await page.goto('/builds');
  await expect(page.getByRole('navigation', { name: 'Choose a release' })).toBeVisible();
  const card = page.getByRole('article', { name: 'Release 2.4.0' });
  const failed = card.getByRole('button', { name: /Show log of linux/ });
  const building = card.getByRole('button', { name: /Show log of darwin/ });
  await activateFrom(building, failed, true);
  await expect(failed).toHaveAttribute('aria-pressed', 'true');
  await expect(failed.getByText('Failed', { exact: true })).toBeVisible();
  await expect(building.getByText('Building', { exact: true })).toBeVisible();
  const stages = card.getByRole('list', { name: 'Stages' });
  await expect(stages).toHaveCount(2);
  await expect(stages.first().locator('.label')).toHaveText(['Claim: done', 'Build: failed', 'Upload: not run', 'Publish: not run']);
  await expect(stages.first().getByText('the gates failed')).toBeVisible();
  await expect(stages.last().getByText('checkout, gates, bundle, notarize')).toBeVisible();
  await expect(stages.last().locator('.label')).toHaveText(['Claim: done', 'Build: in progress', 'Upload: not started', 'Publish: not started']);
  await visibleFocus(failed);
  await capture(card, 'stage-outcomes');
  const panel = page.getByRole('region', { name: 'Job log' });
  const log = panel.getByRole('log', { name: 'Build log' });
  const lines = log.locator('.line');
  await expect(log).toHaveAttribute('aria-live', 'polite');
  await expect(lines).toHaveText(['checking bundle', 'TAURI_PRIVATE_KEY=[redacted]', 'error: bundle unavailable', 'FAIL gates']);
  await expect(log).not.toContainText('synthetic-value');
  await capture(panel, 'clean-output');
  const errors = panel.getByRole('button', { name: 'Errors only' });
  const search = panel.getByRole('searchbox', { name: 'Find in output' });
  await errors.press('Enter');
  await expect(errors).toHaveAttribute('aria-pressed', 'true');
  await expect(lines).toHaveText(['error: bundle unavailable', 'FAIL gates']);
  await search.fill('  BuNdLe ');
  await expect(lines).toHaveText(['error: bundle unavailable']);
  await expect(panel.getByText('1 line', { exact: true })).toBeVisible();
  await capture(panel, 'filtered-error');
  await search.fill('checking');
  await expect(log).toHaveText('No matching lines.');
  await capture(panel, 'no-matches');
  await activateFrom(failed, building);
  await expect(search).toHaveValue('');
  await expect(errors).toHaveAttribute('aria-pressed', 'false');
  await expect(lines).toHaveText(['Bundling for macOS']);
  await expect(panel.getByText('Building', { exact: true })).toBeVisible();
  return { panel, lines, stages };
}

async function builderSettings(page: Page) {
  await page.clock.install();
  await page.goto('/settings#settings-updates');
  const tools = page.getByRole('region', { name: 'App and tools', exact: true });
  await expect(tools.getByRole('button', { name: 'Check for updates' })).toBeVisible();
  await expect(tools.getByText('Command line tool', { exact: true })).toBeVisible();
  await expect(tools.getByRole('checkbox', { name: 'Build releases on this computer' })).not.toBeChecked();
  await expect(tools.getByText('Platform not detected.', { exact: true })).toBeVisible();
  const list = tools.getByRole('list', { name: 'Builders', exact: true });
  await expect(list.getByRole('listitem')).toHaveCount(2);
  await expect(list.getByRole('listitem').filter({ hasText: 'forge' })).toContainText('Linux, x86-64, offline');
  await expect(list.getByRole('listitem').filter({ hasText: 'studio' })).toContainText('macOS, Apple silicon (arm64), online');
  await capture(list, 'builder-availability');
  // The gallery shell rejects unimplemented commands. No OS log folder is opened.
  // Settle the separate CLI sign-in retries before capturing the tools panel.
  await expect(tools.getByText('Retrying command-line sign-in…', { exact: false })).toBeVisible();
  for (const delay of [1_000, 5_000, 15_000]) await page.clock.fastForward(delay);
  const retry = tools.getByRole('button', { name: 'Retry sign-in' });
  await expect(retry).toBeVisible();
  await expect(tools.getByText(/Checking…/)).toHaveCount(0);
  const open = tools.getByRole('button', { name: 'Open log folder' });
  await activateFrom(retry, open);
  await expect(tools.getByRole('alert').filter({ hasText: 'Could not open the log folder.' })).toBeVisible();
  await expect(list.getByRole('button', { name: 'Revoke studio' })).toBeEnabled();
  await capture(tools, 'tools-unavailable');
}

for (const theme of ['dark', 'light'] as const) {
  test.describe('Desktop build diagnostics in ' + theme, () => {
    let writes: string[];
    test.beforeEach(async ({ context, page }) => {
      await installDesktopShell(context, EVERY_STATE);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      writes = await readOnlyBoard(page);
    });
    test.afterEach(async ({ page, hub, watch }) => {
      await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
      expect(writes).toEqual([]);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });

    test('BLD-001: correct an invalid release draft without submitting a release', async ({ page }) => {
      await invalidDraft(page);
    });

    test('BLD-080 BLD-081: isolate filtered failures and follow the selected target through upload', async ({ page, hub }) => {
      const { panel, lines, stages } = await diagnosticLog(page);
      await expect.poll(() => hub.recording.where({ channel: 'graphql-socket', operation: 'BuildJobUpdated' }).length).toBeGreaterThan(0);
      const job = { ...mac, state: 'UPLOADING', uploadingAt: '2026-11-12T12:05:00Z' };
      const logLines = [{ sequence: 1, text: 'Bundling for macOS' }, { sequence: 2, text: 'Uploading bundle' }];
      expect(hub.push('BuildJobUpdated', { buildJobUpdated: { job, logLines } })).toBe(1);
      await expect(lines).toHaveText(['Bundling for macOS', 'Uploading bundle']);
      await expect(panel.getByText('Uploading', { exact: true })).toBeVisible();
      await expect(stages.last().locator('.label')).toHaveText(['Claim: done', 'Build: done', 'Upload: in progress', 'Publish: not started']);
      await capture(panel, 'live-upload');
    });

    test('BLD-025 LOG-008: retain builder availability when desktop tools fail', async ({ page }) => {
      await builderSettings(page);
    });
  });
}
