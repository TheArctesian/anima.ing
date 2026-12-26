import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const request = {
  id: '0190a000-0000-7000-8001-000000000111',
  revision: 1,
  routeId: '0190a000-0000-7000-8005-000000000111',
  deviceId: '0190a000-0000-7000-8002-000000000002',
  applicationId: '0190a000-0000-7000-8009-000000000111',
  name: 'photos.apps.example.net',
  kind: 'WEB', access: 'PRIVATE', port: 3000, listenPort: null, protocol: null,
  rule: 'HUB_BOUND_TXT', expiresAt: '2027-01-11T12:00:00Z',
  state: 'PENDING_REVIEW', blocker: 'OPERATOR_APPROVAL_REQUIRED', receipt: null,
};
const receipt = {
  routeId: request.routeId, checkedAt: '2027-01-11T11:30:00Z',
  observation: 'VERIFIED', proof: 'PROVEN', failedReads: 0, waitsFor: 'CERTIFICATE',
};
const checked = { ...request, state: 'CHECKED', blocker: null, receipt };
const path = '/hosting/routes/check/' + request.id;

async function serveReview(page: Page) {
  let reads = 0;
  let proofs = 0;
  const replies = [
    { ...checked, receipt: { ...receipt, routeId: 'different-route' } },
    // Re-reading the same request around a mismatched proof must not unlock approval.
    request, request,
    { ...request, state: 'CHECKING', blocker: null },
    checked,
  ];
  await onOperations(page, ['ReviewHostingRouteCheck'], route => {
    expect(route.request().postDataJSON()).toMatchObject({ variables: { id: request.id } });
    return route.fulfill({ json: { data: { hostingRouteCheckReview: replies[reads++] } } });
  });
  await onOperations(page, ['SavedProofForReview'], route => {
    expect(route.request().postDataJSON()).toMatchObject({ variables: { id: request.routeId } });
    proofs++;
    const other = { ...request, id: request.routeId, port: 8000, proof: 'PROVEN', checkedAt: null };
    return route.fulfill({ json: { data: { applicationRoute: other } } });
  });
  return () => ({ reads, proofs });
}

async function readAgain(button: Locator, phone: boolean) {
  if (phone) {
    // A text resize can add a navigation row. Wait for its ResizeObserver to reserve
    // that space before scrolling to the last control in the document.
    await button.evaluate(() => document.fonts.ready);
    await expect.poll(() => button.evaluate(() => {
      const bar = document.getElementById('main-nav');
      const reserved = document.documentElement.style.getPropertyValue('--measured-phone-bar');
      return bar !== null && Number.parseFloat(reserved) === Math.ceil(bar.getBoundingClientRect().height);
    })).toBe(true);
    await button.evaluate(node => node.scrollIntoView({ block: 'center' }));
    const size = await button.evaluate(node => {
      const box = node.getBoundingClientRect();
      const nav = document.getElementById('main-nav')?.getBoundingClientRect();
      return { height: box.height, clear: nav !== undefined && box.bottom <= nav.top };
    });
    expect(size.height).toBeGreaterThanOrEqual(44);
    expect(size.clear).toBe(true);
    await button.tap();
  } else await button.press('Enter');
}

async function capture(page: Page, file: string) {
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: test.info().outputPath(file), scale: 'css', animations: 'disabled' });
}

for (const width of [320, 390, 1280]) {
  const phone = width < 768;
  test.describe('H111 route review at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });

    test('reject a different receipt and changed proof target before reading the saved outcome', async ({ page, hub, watch }) => {
      const counts = await serveReview(page);
      await page.addInitScript(size => {
        localStorage.setItem('anima.theme', size === 390 ? 'light' : 'dark');
        if (size === 320) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
      }, width);
      await page.goto(path);
      const retry = page.getByRole('button', { name: 'Read again' });
      const title = page.getByRole('heading', { name: 'Review route DNS check' });
      const outcome = page.getByRole('region', { name: 'DNS check receipt' });
      await expect(page.getByRole('heading', { name: 'Route check unavailable' })).toBeVisible();
      await expect(outcome).toHaveCount(0);
      if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
      await capture(page, 'unavailable.png');
      await readAgain(retry, phone);
      await expect(page.getByText('Read the current proof before approving this route.')).toBeVisible();
      await expect(page.getByLabel('Authenticator code')).toHaveCount(0);
      await expect(page.getByRole('button', { name: 'Approve DNS check' })).toHaveCount(0);
      if (!phone) await expect(title).toBeFocused();
      await readAgain(retry, phone);
      await expect(page.getByText('DNS check in progress')).toBeVisible();
      await expect(outcome).toHaveCount(0);
      await readAgain(retry, phone);
      await expect(outcome).toContainText('Ownership verified');
      await expect(outcome).toContainText('Waiting for a certificate');
      if (!phone) await expect(title).toBeFocused();
      await expect(outcome.getByRole('link')).toHaveAttribute('href', '/hosting/routes?route=' + request.routeId);
      const review = page.getByRole('region', { name: 'Review route DNS check' });
      await expect(review).toContainText('Hub-bound TXT value');
      await expect(review).toContainText('3000');
      await outcome.scrollIntoViewIfNeeded();
      await capture(page, 'receipt.png');
      const current = outcome.getByRole('link');
      if (phone) {
        await current.evaluate(node => node.scrollIntoView({ block: 'center' }));
        await current.tap({ trial: true });
      } else {
        await page.keyboard.press('Tab');
        await expect(current).toBeFocused();
        await page.keyboard.press('Tab');
        await expect(review.getByRole('link', { name: request.deviceId })).toBeFocused();
        await page.keyboard.press('Shift+Tab');
        await expect(current).toBeFocused();
      }
      const spill = await review.evaluate(el => Array.from(el.querySelectorAll('p, h2, h3, dl, footer, button, a'))
        .filter(node => node.scrollWidth > node.clientWidth + 1 || node.getBoundingClientRect().right > innerWidth + 1)
        .map(node => node.tagName));
      expect(spill).toEqual([]);
      expect(counts()).toEqual({ reads: 5, proofs: 1 });
      expect(hub.recording.where({ operation: 'ApproveHostingRouteCheck' })).toHaveLength(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

test('H111 a slow retry never takes focus from navigation and never reopens an expired review', async ({ page, hub, watch }) => {
  let resume!: () => void;
  const hold = new Promise<void>(resolve => { resume = resolve; });
  let reads = 0;
  await onOperations(page, ['ReviewHostingRouteCheck'], async route => {
    reads++;
    if (reads === 1) return route.fulfill({ json: { data: { hostingRouteCheckReview: null } } });
    await hold;
    return route.fulfill({ json: { data: { hostingRouteCheckReview: { ...request, state: 'EXPIRED', blocker: null } } } });
  });
  await page.goto(path);
  const nav = page.getByRole('navigation', { name: 'Main', exact: true });
  const devices = nav.getByRole('link', { name: 'Devices', exact: true });
  await page.getByRole('button', { name: 'Read again' }).press('Enter');
  try {
    await expect(page.getByRole('status', { name: 'Reading route check review' })).toBeVisible();
    await devices.focus();
    await expect(devices).toBeFocused();
  } finally {
    resume();
  }
  await expect(page.getByText('Review expired')).toBeVisible();
  await expect(page.getByText('Prepare a new request for another check of this route.')).toBeVisible();
  await expect(page.getByLabel('Authenticator code')).toHaveCount(0);
  await expect(devices).toBeFocused();
  expect(reads).toBe(2);
  expect(hub.recording.where({ operation: 'SavedProofForReview' })).toHaveLength(0);
  expect(hub.recording.where({ operation: 'ApproveHostingRouteCheck' })).toHaveLength(0);
  expect(watch.pageErrors).toEqual([]);
});

test.describe('H111 narrow pending review', () => {
  test.use({ viewport: { width: 320, height: 844 }, hasTouch: true });

  test('only a fresh matching proof allows review and stale status removes the form', async ({ page, hub, watch }) => {
    let reads = 0;
    let proofs = 0;
    await onOperations(page, ['ReviewHostingRouteCheck'], route => {
      reads++;
      const current = reads <= 4 ? request : { ...request, blocker: 'REVIEW_STALE' };
      return route.fulfill({ json: { data: { hostingRouteCheckReview: current } } });
    });
    await onOperations(page, ['SavedProofForReview'], route => {
      proofs++;
      const saved = { ...request, id: request.routeId, proof: 'WAITING', checkedAt: null };
      return route.fulfill({ json: { data: { applicationRoute: proofs === 1 ? null : saved } } });
    });
    await page.goto(path);
    const retry = page.getByRole('button', { name: 'Read again' });
    const code = page.getByLabel('Authenticator code');
    const approve = page.getByRole('button', { name: 'Approve DNS check' });
    await expect(page.getByText('Read the current proof before approving this route.')).toBeVisible();
    await expect(code).toHaveCount(0);
    await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    await readAgain(retry, true);
    await expect(page.getByText('Waiting for proof', { exact: true })).toBeVisible();
    await expect(code).toHaveValue('');
    await expect(approve).toBeEnabled();
    for (const control of [code, approve]) {
      const box = await control.evaluate(el => el.getBoundingClientRect().toJSON());
      expect(box.height).toBeGreaterThanOrEqual(44);
      expect(box.left).toBeGreaterThanOrEqual(0);
      expect(box.right).toBeLessThanOrEqual(320);
    }
    await code.evaluate(node => node.scrollIntoView({ block: 'center' }));
    await capture(page, 'pending.png');
    await readAgain(retry, true);
    await expect(page.getByText('Route changed since preparation')).toBeVisible();
    await expect(approve).toHaveCount(0);
    await expect(code).toHaveCount(0);
    expect(reads).toBe(5);
    expect(proofs).toBe(2);
    expect(hub.recording.where({ operation: 'ApproveHostingRouteCheck' })).toHaveLength(0);
    expect(watch.pageErrors).toEqual([]);
  });
});
