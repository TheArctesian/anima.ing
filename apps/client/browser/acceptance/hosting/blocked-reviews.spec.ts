import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../gallery/steps';
import { expect, test } from '../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });
const id = '0190a000-0000-7000-8008-000000000113';
const machine = '0190a000-0000-7000-8002-000000000012';
const other = '0190a000-0000-7000-8002-000000000013';
const expiresAt = '2099-09-01T12:00:00Z';

async function serve(page: Page, operation: string, answer: (attempt: number) => object) {
  const reads: unknown[] = [];
  await onOperations(page, [operation], route => {
    reads.push((route.request().postDataJSON() as { variables: unknown }).variables);
    return route.fulfill({ json: { data: answer(reads.length) } });
  });
  return reads;
}

async function capture(target: Locator, name: string) {
  const page = target.page();
  await expect(target).toBeVisible();
  await page.evaluate(() => document.fonts.ready);
  await target.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect.poll(() => target.evaluate(node => {
    const { top, bottom, left, right } = node.getBoundingClientRect();
    return document.documentElement.scrollWidth <= innerWidth && node.scrollWidth <= node.clientWidth + 1 &&
      [top + 2, bottom - 2].every(y => node.contains(document.elementFromPoint((left + right) / 2, y)));
  })).toBe(true);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function retry(button: Locator, phone: boolean, name: string) {
  const page = button.page();
  await expect(button).toBeVisible();
  if (!phone) {
    const key = process.platform === 'darwin' && test.info().project.name === 'webkit' ? 'Alt+Tab' : 'Tab';
    for (let step = 0; step < 48; step++) {
      if (await button.evaluate(node => node === document.activeElement)) break;
      await page.keyboard.press(key);
    }
    await expect(button).toBeFocused();
    await expect(button).toHaveCSS('outline-style', 'solid');
  }
  await capture(button, name);
  if (phone) await button.tap();
  else await page.keyboard.press('Enter');
}

async function changedRoute(page: Page, phone: boolean) {
  const reviewPath = '/hosting/route-removals/' + id;
  const reads = await serve(page, 'ReviewHostingRouteRemoval', attempt => ({
    hostingRouteRemovalReview: attempt === 1 ? null : {
      request: { id, revision: 1, state: 'PENDING_REVIEW', blocker: 'OPERATOR_APPROVAL_REQUIRED',
        expiresAt, reviewPath, receipt: null },
      issue: 'TARGET_CHANGED_OR_MISSING', target: null, reviewDigest: null,
    },
  }));
  await page.goto(reviewPath);
  const panel = page.getByRole('region', { name: 'Review route removal' });
  const status = panel.getByRole('status');
  await expect(status).toContainText('operator who owns the request');
  await expect(panel.locator('form')).toHaveCount(0);
  await retry(panel.getByRole('button', { name: 'Read request again' }), phone, 'owner-unavailable');
  await expect(status).toContainText('The original route changed or is missing.');
  await expect(panel.getByRole('link', { name: 'Back to Routes' })).toHaveAttribute('href', '/hosting/routes');
  await expect(panel.getByText(id, { exact: true })).toBeVisible();
  await expect(panel.locator('form, input, button')).toHaveCount(0);
  await expect(panel.getByRole('heading', { name: 'Removal receipt' })).toHaveCount(0);
  await capture(status, 'route-changed');
  expect(reads).toEqual([{ id }, { id }]);
}

async function expiredProposal(page: Page, phone: boolean) {
  const reads = await serve(page, 'DeviceThresholdRequestReview', attempt => ({
    deviceThresholdReview: {
      request: { id, deviceId: attempt === 1 ? other : machine, revision: '0190a000-0000-7000-8003-000000000125',
        ruleId: '0190a000-0000-7000-8002-000000000125', ruleRevision: null, operation: 'UPDATE',
        state: attempt === 1 ? 'PENDING' : 'EXPIRED', expiresAt: attempt === 1 ? expiresAt : '2020-09-01T12:00:00Z' },
      metric: 'MEMORY', previousThresholdBasisPoints: 7000, proposedThresholdBasisPoints: 7500,
      previousMuteUntil: null, proposedMuteUntil: null, destinationIds: [],
      approvalIntent: attempt === 1 ? 'synthetic-foreign-intent' : null,
    },
  }));
  await page.goto('/hosting/machines/' + machine + '/thresholds/review/' + id);
  const unavailable = page.getByRole('region', { name: 'Threshold review unavailable' });
  await expect(unavailable).toContainText('for the exact device');
  await expect(unavailable).not.toContainText(other);
  await expect(unavailable.locator('form')).toHaveCount(0);
  await retry(unavailable.getByRole('button', { name: 'Read again' }), phone, 'wrong-machine');
  const panel = page.getByRole('region', { name: 'Update threshold rule' });
  await expect(panel.getByRole('status')).toHaveText('This proposal expired. Prepare a new request.');
  await expect(panel.getByRole('link', { name: 'Back to machine' })).toHaveAttribute('href', '/hosting/machines/' + machine);
  await expect(panel.locator('dd')).toHaveText([machine, id, 'Memory', '70%', '75%', '0190a000-0000-7000-8002-000000000125', /2020/]);
  await expect(panel.locator('form, button')).toHaveCount(0);
  await capture(panel.getByRole('status'), 'proposal-expired');
  expect(reads).toEqual([{ id }, { id }]);
}

async function hostedInstall(page: Page) {
  const recipeRevision = 'b'.repeat(64);
  const reads = await serve(page, 'HostingReview', () => ({
    hostingReview: {
      id, revision: 1, expiresAt, state: 'PENDING_REVIEW', blocker: 'HOSTED_APPROVAL_UNAVAILABLE',
      entryId: 'vaultwarden', entryName: 'Vaultwarden', entryVersion: '1.34.3', recipeRevision,
      deviceId: machine, deviceName: 'atlas', needsOpenToNetwork: true, jobId: null, jobState: null, applicationId: null,
    },
  }));
  await page.goto('/hosting/requests/' + id);
  const panel = page.getByRole('region', { name: 'Review catalogue install' });
  const reason = panel.getByText('This hosted hub can track requests. Browser approval is unavailable.');
  await expect(panel.getByRole('link', { name: 'atlas' })).toHaveAttribute('href', '/hosting/machines/' + machine);
  await expect(panel.getByText(/This recipe publishes a network port/)).toBeVisible();
  await expect(panel.getByText(recipeRevision, { exact: true })).toBeVisible();
  await expect(panel.locator('form, input, button')).toHaveCount(0);
  await capture(reason, 'hosted-install');
  await capture(panel.getByText('Recipe revision', { exact: true }), 'network-policy');
  expect(reads).toEqual([{ id }]);
}

for (const [width, theme] of [[390, 'dark'], [1280, 'light']] as const) {
  test.describe('Blocked Hosting reviews at ' + String(width) + 'px', () => {
    const phone = width === 390;
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });
    test.beforeEach(async ({ page }) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    });
    test.afterEach(({ hub, watch }) => {
      for (const operation of ['ApproveExactHostingRouteRemoval', 'DeviceThresholdApprovalForReview',
        'ApproveHostingReview', 'VerifyRemovedHostingRoute', 'HostingInstallObservation']) {
        expect(hub.recording.where({ operation })).toHaveLength(0);
      }
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });

    test('H113 reread detects a changed route without offering approval', ({ page }) =>
      changedRoute(page, phone));
    test('H125 a mismatched device then an expired proposal cannot change thresholds', ({ page }) =>
      expiredProposal(page, phone));
    test('H65 hosted install preserves the network warning without browser approval', ({ page }) =>
      hostedInstall(page));
  });
}
