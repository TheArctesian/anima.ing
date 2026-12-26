import type { Locator, Page } from '@playwright/test';
import type { HostingRouteRequestReviewFieldsFragment as Review } from '../../../../src/lib/hub/generated/graphql';
import { checkApprovalFocus } from '../../../gallery/hosting/routes/approval';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const pending: Review = {
  id: '0190a000-0000-7000-8002-000000000011', revision: 3, name: 'photos.apps.example.net',
  applicationId: '0190a000-0000-7000-8009-000000000001', deviceId: '0190a000-0000-7000-8002-000000000012',
  deviceName: 'atlas', publishedPort: 3000, access: 'PRIVATE', sameSiteAsHub: true,
  state: 'PENDING_REVIEW', blocker: 'OPERATOR_APPROVAL_REQUIRED', expiresAt: '2027-01-11T15:00:00Z',
  routeId: null, waitsFor: null,
};
const path = '/hosting/routes/requests/' + pending.id;
const registered: Review = {
  ...pending, state: 'REGISTERED', blocker: null, waitsFor: 'CERTIFICATE', routeId: '0190a000-0000-7000-8030-000000000020',
};

async function fixture(page: Page) {
  let resume!: () => void;
  const hold = new Promise<void>(resolve => { resume = resolve; });
  let review: Review | null = null;
  let attempts = 0;
  await onOperations(page, ['ReviewPrivateHostingRoute'], async route => {
    expect(route.request().postDataJSON()).toMatchObject({ variables: { id: pending.id } });
    await hold;
    if (!review) return route.fulfill({ json: { errors: [{
      message: 'Only the owning operator can review the request.', extensions: { code: 'FORBIDDEN' },
    }] } });
    return route.fulfill({ json: { data: { hostingRouteReview: review } } });
  });
  await onOperations(page, ['RegisterPrivateHostingRoute'], route => {
    expect(route.request().postDataJSON()).toMatchObject({
      variables: { input: { id: pending.id, revision: pending.revision, totpCode: '104762' } },
    });
    attempts++;
    return route.fulfill({ json: { data: { approveHostingRouteRequest: { ...registered, revision: pending.revision - 1 } } } });
  });
  return { resume, reply: (next: Review) => { review = next; }, attempts: () => attempts };
}

async function show(page: Page, target: Locator, file: string) {
  await target.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await expect(target).toBeInViewport({ ratio: 1 });
  await page.screenshot({ path: test.info().outputPath(file + '.png'), scale: 'css', animations: 'disabled' });
  const fits = await target.evaluate(node => {
    const box = node.getBoundingClientRect();
    const touchFits = window.innerWidth >= 768 || !node.matches('button, a') || box.height >= 44;
    return touchFits && node.scrollWidth <= node.clientWidth && [box.top + 2, box.bottom - 2].every(y =>
      node.contains(document.elementFromPoint(box.left + box.width / 2, y)));
  });
  expect(fits).toBe(true);
}

async function openReview(page: Page, width: number, theme: string) {
  const server = await fixture(page);
  await page.addInitScript(settings => {
    localStorage.setItem('anima.theme', settings.theme);
    if (settings.width === 320) {
      localStorage.setItem('anima.typeface.ui', 'opendyslexic');
      document.addEventListener('DOMContentLoaded', () => { document.documentElement.style.fontSize = '200%'; });
    }
  }, { width, theme });
  await page.goto(path);
  try {
    await expect(page.getByRole('status', { name: 'Reading private route request' })).toBeVisible();
    await page.evaluate(() => document.fonts.ready);
  } finally {
    server.resume();
  }
  return server;
}

async function rejectMismatched(page: Page, server: Awaited<ReturnType<typeof fixture>>, activate: (button: Locator) => Promise<void>) {
  const retry = page.getByRole('button', { name: 'Read again' });
  const route = page.getByRole('link', { name: 'Open registered route' });
  const code = page.getByLabel('Authenticator code');
  await expect(page.getByRole('heading', { name: 'Private route request unavailable' })).toBeVisible();
  await expect(route).toHaveCount(0);
  await expect(code).toHaveCount(0);
  await show(page, retry, 'unavailable');
  server.reply({ ...registered, id: registered.deviceId });
  const mismatch = page.waitForResponse(response => response.request().postData()?.includes('query ReviewPrivateHostingRoute') === true);
  await activate(retry);
  await mismatch;
  await expect(retry).toBeVisible();
  await expect(route).toHaveCount(0);
  await expect(code).toHaveCount(0);
  return retry;
}

for (const [width, theme] of [[320, 'dark'], [390, 'light'], [1280, 'dark'], [1280, 'light'], [800, 'light']] as const) {
  const phone = width < 768;
  const activate = (button: Locator) => phone ? button.tap() : button.press('Enter');
  test.describe('H109 private route at ' + String(width) + 'px ' + theme, () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });

    test('reject mismatched requests and receipts, then read the expired request', async ({ page, watch }) => {
      const server = await openReview(page, width, theme);
      const retry = await rejectMismatched(page, server, activate);
      const route = page.getByRole('link', { name: 'Open registered route' });
      const code = page.getByLabel('Authenticator code');
      server.reply(pending);
      await activate(retry);
      const panel = page.getByRole('region', { name: 'Review private route' });
      await expect(panel.getByText(pending.applicationId)).toBeVisible();
      const machine = panel.getByRole('link', { name: pending.deviceName });
      await expect(machine).toHaveAttribute('href', '/hosting/machines/' + pending.deviceId);
      if (phone) await show(page, machine, 'machine');
      await expect(panel.getByText('3000')).toBeVisible();
      await expect(panel.getByText(/This name shares the Hub/)).toBeVisible();
      const approve = panel.getByRole('button', { name: 'Approve pending route' });
      if (!phone) await checkApprovalFocus(page, 'Approve pending route');
      await show(page, approve, 'pending');
      await code.fill('104762');
      await activate(approve);
      await expect(panel.getByRole('alert')).toContainText('did not return an approval receipt');
      await expect(code).toHaveValue('');
      await expect(route).toHaveCount(0);
      await show(page, retry, 'problem');
      server.reply({ ...pending, state: 'EXPIRED', blocker: null, expiresAt: '2024-01-11T15:00:00Z' });
      await activate(retry);
      await expect(panel.getByRole('status')).toHaveText('Request expired');
      await expect(code).toHaveCount(0);
      await expect(approve).toHaveCount(0);
      await expect(panel.getByRole('alert')).toHaveCount(0);
      await show(page, panel.getByText(/Prepare the route again/), 'expired');
      server.reply({ ...pending, blocker: 'HOSTED_APPROVAL_UNAVAILABLE' });
      await page.reload();
      await expect(panel.getByRole('status')).toHaveText('Hosted approval unavailable');
      await expect(code).toHaveCount(0);
      await expect(approve).toHaveCount(0);
      await show(page, panel.getByText(/Browser approval is unavailable/), 'hosted');
      server.reply(registered);
      await page.reload();
      await expect(route).toHaveAttribute('href', '/hosting/routes?route=' + registered.routeId);
      await expect(panel.getByRole('heading', { name: 'Waiting for a certificate' })).toBeVisible();
      await expect(code).toHaveCount(0);
      if (phone) await show(page, route, 'link');
      await show(page, panel.getByRole('region', { name: 'Route receipt' }), 'registered');
      expect(server.attempts()).toBe(1);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
