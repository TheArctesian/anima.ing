import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const id = '0190a000-0000-7000-8001-000000000075';
const reviewPath = '/hosting/catalogue/overrides/' + id;
const request = {
  id, reviewPath, revision: 3, state: 'PENDING_REVIEW', blocker: 'OPERATOR_APPROVAL_REQUIRED',
  applicationId: '0190a000-0000-7000-8002-000000000075', expiresAt: '2027-01-23T11:30:00Z',
  plan: {
    entryId: 'relay', entryName: 'Relay', entryVersion: '2.1', recipeRevision: 'c'.repeat(64), digest: 'a'.repeat(64),
    deviceId: '0190a000-0000-7000-8003-000000000075', deviceName: 'Atlas', imageDigests: ['sha256:' + 'f'.repeat(64)],
    effective: [{ slot: 'display-enabled', label: 'Display details',
      default: { __typename: 'CatalogueOverrideBooleanValue', enabled: false },
      effective: { __typename: 'CatalogueOverrideBooleanValue', enabled: true } }],
  },
  admission: { state: 'CHECKED', reason: null, readAt: '2027-01-23T11:10:00Z', expiresAt: '2027-01-23T11:10:45Z' },
  jobId: null, jobState: null, health: null, outcome: null,
};

async function failedRecheck(page: Page) {
  let reads = 0;
  let checks = 0;
  let approvals = 0;
  await onOperations(page, ['CatalogueOverrideReview'], route => {
    expect(route.request().postDataJSON()).toMatchObject({ variables: { id } });
    reads++;
    const review = reads === 2 ? { ...request, plan: { ...request.plan, digest: 'd'.repeat(64), deviceName: 'Other' } } : request;
    return route.fulfill({ json: { data: { catalogueOverrideReview: review } } });
  });
  await onOperations(page, ['CheckCatalogueOverride'], route => {
    expect(route.request().postDataJSON()).toMatchObject({ variables: { id, revision: 3 } });
    checks++;
    return route.fulfill({ json: { errors: [{ message: 'Check unavailable', extensions: { code: 'CONFLICT' } }] } });
  });
  await onOperations(page, ['ApproveCatalogueOverride'], route => {
    approvals++;
    return route.abort();
  });
  return () => ({ reads, checks, approvals });
}

for (const width of [390, 1280]) {
  const phone = width === 390;
  test.describe(`H75 machine recheck at ${width}px`, () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });

    test('close stale approval until the original request and plan are confirmed', async ({ page, watch }, info) => {
      await page.clock.setFixedTime(Date.parse('2027-01-23T11:10:05Z'));
      await page.addInitScript(light => localStorage.setItem('anima.theme', light ? 'light' : 'dark'), phone);
      const counts = await failedRecheck(page);
      await page.goto(reviewPath);
      const review = page.getByRole('region', { name: 'Review Relay configuration' });
      const code = review.getByLabel('Authenticator code');
      const check = review.getByRole('button', { name: 'Check machine' });
      const approve = review.getByRole('button', { name: 'Approve and queue apply' });
      const refresh = review.getByRole('button', { name: 'Refresh status' });
      const alert = review.getByRole('alert');
      const capture = (name: string) => page.screenshot({ path: info.outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
      const activate = async (button: Locator) => {
        if (!phone) return button.press('Enter');
        await button.evaluate(node => node.scrollIntoView({ block: 'center' }));
        expect(await button.evaluate(node => {
          const { height, left, top, width } = node.getBoundingClientRect();
          return height >= 44 && node.contains(document.elementFromPoint(left + width / 2, top + height / 2));
        })).toBe(true);
        await button.tap();
      };
      await expect(approve).toBeVisible();
      await code.fill('000000');
      await activate(check);
      await expect(alert).toContainText('The check could not be confirmed');
      await capture('failed');
      await expect(review.getByText('Checked', { exact: true })).toHaveCount(0);
      await expect(code).toHaveCount(0);
      await expect(approve).toHaveCount(0);
      await expect(check).toBeDisabled();
      await activate(refresh);
      await expect(alert).toContainText('could not confirm the exact review');
      await expect(review).toContainText('Atlas');
      await expect(review).not.toContainText('Other');
      await expect(approve).toHaveCount(0);
      await expect(check).toBeDisabled();
      await capture('mismatch');
      await activate(refresh);
      await expect(alert).toHaveCount(0);
      await expect(code).toHaveValue('');
      await expect(approve).toBeVisible();
      await expect(check).toBeEnabled();
      if (!phone) await expect(refresh).toBeFocused();
      await approve.evaluate(node => node.scrollIntoView({ block: 'center' }));
      await capture('recovered');
      expect(counts()).toEqual({ reads: 3, checks: 1, approvals: 0 });
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
