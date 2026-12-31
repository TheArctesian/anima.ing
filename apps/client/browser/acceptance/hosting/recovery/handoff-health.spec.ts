import type { Locator, Page, Route } from '@playwright/test';
import inventory from '../../../../../../crates/anima-cli/tests/it/containers/applications.json' with { type: 'json' };
import { activityFixture } from '../../../gallery/hosting/applications/fixtures/activity';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const { id: deviceId, name: deviceName } = inventory.readable;
const applicationId = inventory.other;
const requestId = '0190a000-0000-7000-8002-000000000011';
const operationId = '0190a000-0000-7000-8002-000000000013';
const receiptPath = '/hosting/requests/' + requestId;

function variables(route: Route): unknown {
  return (route.request().postDataJSON() as { variables: unknown }).variables;
}

async function handoff(page: Page) {
  await activityFixture(page);
  const history: unknown[] = [];
  const requests: unknown[] = [];
  const observations: unknown[] = [];
  await onOperations(page, ['HostingApplyRecoveryPage'], route => {
    history.push(variables(route));
    const rows = [{
      deviceId, applicationId, operationId, requestId, source: 'HANDOFF', queuedAt: '2026-12-11T15:00:00Z',
      state: 'RUNNING', failure: null, observedHealth: null,
    }];
    return route.fulfill({ json: { data: { hostingApplyRecovery: { rows, nextCursor: null } } } });
  });
  await onOperations(page, ['HostingReview'], route => {
    requests.push(variables(route));
    const hostingReview = {
      id: requestId, entryId: 'vaultwarden', entryName: 'Vaultwarden', entryVersion: '1.34.3',
      deviceId, deviceName, recipeRevision: 'b'.repeat(64), revision: 1, state: 'QUEUED', blocker: null,
      expiresAt: '2026-12-11T15:15:00Z', needsOpenToNetwork: false, jobId: operationId, applicationId, jobState: 'RUNNING',
    };
    return route.fulfill({ json: { data: { hostingReview } } });
  });
  await onOperations(page, ['HostingInstallObservation'], route => {
    observations.push(variables(route));
    // Same operation and machine, but the first read belongs to another application.
    const wrong = observations.length === 1;
    const applicationApply = {
      id: operationId, deviceId, applicationId: wrong ? inventory.managed : applicationId,
      state: 'done', health: wrong ? 'healthy' : 'unhealthy',
    };
    return route.fulfill({ json: { data: { applicationApply } } });
  });
  return { history, requests, observations };
}

async function capture(target: Locator, name: string) {
  await expect(target).toBeVisible();
  await target.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect.poll(() => target.evaluate(node => {
    const { left, width, top, bottom } = node.getBoundingClientRect();
    return node.scrollWidth <= node.clientWidth + 1 && [top + 2, bottom - 2].every(y =>
      node.contains(document.elementFromPoint(left + width / 2, y)));
  })).toBe(true);
  await target.page().screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function openHistory(page: Page, phone: boolean) {
  await page.goto('/hosting');
  const machine = page.getByRole('combobox', { name: 'Machine', exact: true });
  await machine.selectOption(deviceId);
  await expect(machine.locator('option:checked')).toHaveText(deviceName);
  const recover = page.getByRole('link', { name: 'Recover installs' });
  await expect(recover).toHaveAttribute('href', '/hosting/install-history?device=' + deviceId);
  await page.evaluate(() => document.fonts.ready);
  await capture(recover, 'machine-filter');
  if (phone) await recover.tap();
  else await recover.press('Enter');

  const history = page.getByRole('region', { name: 'Recover installs' });
  await expect(history.getByRole('combobox', { name: 'Machine' })).toHaveValue(deviceId);
  const row = history.getByRole('list', { name: 'Recovered installs' }).getByRole('listitem');
  await expect(row.getByText(deviceName, { exact: true })).toBeVisible();
  await expect(row.getByText('Reviewed handoff')).toBeVisible();
  await expect(row.getByText(operationId)).toBeVisible();
  await expect(row.getByRole('definition')).toHaveText(['Running', 'Health unavailable']);
  const open = row.getByRole('link', { name: 'Open receipt' });
  await expect(open).toHaveAttribute('href', receiptPath);
  if (!phone) {
    await history.getByRole('button', { name: 'Refresh results' }).focus();
    await page.keyboard.press(process.platform === 'darwin' && test.info().project.name === 'webkit' ? 'Alt+Tab' : 'Tab');
    await expect(open).toBeFocused();
    await expect(open).toHaveCSS('outline-style', 'solid');
    await expect(open).not.toHaveCSS('outline-width', '0px');
  } else {
    expect(await open.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
  }
  await capture(row, 'reviewed-handoff');
  await expect(open).toBeInViewport({ ratio: 1 });
  if (phone) await open.tap();
  else await page.keyboard.press('Enter');
}

for (const [width, theme] of [[390, 'dark'], [1280, 'light']] as const) {
  test.describe('Install handoff health at ' + String(width) + 'px', () => {
    const phone = width === 390;
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });

    test('reject a different application’s healthy result and retry the same install without reapproval', async ({ page, hub, watch }) => {
      const feed = await handoff(page);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await openHistory(page, phone);
      await expect(page).toHaveURL(receiptPath);
      const review = page.getByRole('region', { name: 'Catalogue install', exact: true });
      await expect(review.getByRole('link', { name: deviceName })).toHaveAttribute('href', '/hosting/machines/' + deviceId);
      await expect(review.getByRole('button', { name: 'Approve and queue install' })).toHaveCount(0);
      const progress = review.getByRole('region', { name: 'Install progress' });
      await expect(progress.getByRole('status')).toHaveText('The latest operation status is unavailable.');
      await expect(progress.getByText('Queue receipt · Accepted')).toBeVisible();
      await expect(progress.getByText('Unavailable', { exact: true })).toHaveCount(2);
      await expect(progress.getByText('Completed', { exact: true })).toHaveCount(0);
      await expect(progress.getByText('Healthy', { exact: true })).toHaveCount(0);
      await expect(progress.getByText(inventory.managed, { exact: true })).toHaveCount(0);
      await expect(progress.getByText(applicationId, { exact: true })).toBeVisible();
      const retry = progress.getByRole('button', { name: 'Retry status read' });
      await capture(progress, 'mismatched-observation');
      expect(feed.observations).toEqual([{ id: operationId }]);
      if (phone) await retry.tap();
      else await retry.press('Enter');

      await expect(progress.getByText('Completed', { exact: true })).toBeVisible();
      await expect(progress.getByText('Unhealthy', { exact: true })).toBeVisible();
      await expect(progress).toContainText('Check the unhealthy application before starting another install.');
      await expect(progress.getByText(operationId, { exact: true })).toBeVisible();
      await expect(progress.getByText(applicationId, { exact: true })).toBeVisible();
      await expect(progress.getByRole('status')).toHaveCount(0);
      await expect(retry).toHaveCount(0);
      await capture(progress, 'completed-unhealthy');
      expect(feed.history).toEqual([{ input: { deviceId, applicationId: null, after: null } }]);
      expect(feed.requests).toEqual([{ id: requestId }]);
      expect(feed.observations).toEqual([{ id: operationId }, { id: operationId }]);
      for (const operation of ['ApproveHostingReview', 'HostingQueueApply', 'HostingQueueApplyFromRepository']) {
        expect(hub.recording.where({ operation })).toHaveLength(0);
      }
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
