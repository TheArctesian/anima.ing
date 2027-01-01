import type { Locator, Page } from '@playwright/test';
import inventory from '../../../../../../crates/anima-cli/tests/it/containers/routes.json' with { type: 'json' };
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });
const id = '193f1cef-4f9e-4dbf-9f3a-698c57d8a92b';
const zone = 'example.test';
const reviewPath = '/hosting/routes/domain/' + id;
const issue = 'Manual zones could not be read.';
const pending = { id, zone, state: 'PENDING_DNS_PROOF' };

async function fixture(page: Page) {
  const deviceId = 'device-atlas';
  const devices = { edges: [{ node: { id: deviceId, name: 'atlas', ssh: { enabled: true } } }] };
  const applicationRoutes = [{ ...inventory.routes[0], deviceId, certificateNotAfter: null }];
  await onOperations(page, ['ApplicationRoutes'], request => request.fulfill({ json: { data: { applicationRoutes, devices } } }));
  await onOperations(page, ['RouteMachines'], request => request.fulfill({ json: { data: { devices } } }));
  await onOperations(page, ['Containers'], request => request.fulfill({ json: { data: { containers: [] } } }));
  let reads = 0;
  await onOperations(page, ['HostingDomainZones'], request => {
    reads++;
    if (reads === 1) {
      return request.fulfill({ json: { errors: [{ message: issue, extensions: { code: 'CONFLICT' } }] } });
    }
    return request.fulfill({ json: { data: { hostingDomainZones: [pending] } } });
  });
  const selected: unknown[] = [];
  await onOperations(page, ['HostingDomainStatus'], request => {
    selected.push((request.request().postDataJSON() as { variables: unknown }).variables);
    return request.fulfill({ json: { data: { hostingDomainStatus: {
      ...pending, proposedZone: zone, reviewPath, selectedAt: '2030-05-05T12:01:00Z', expiresAt: '2030-05-05T12:30:00Z',
      lastVerifiedAt: null, account: null, capabilities: [], credentialExpiresAt: null, reconnectReason: null,
    } } } });
  });
  return { reads: () => reads, selected };
}

async function reveal(target: Locator, name?: string) {
  await expect(target).toBeVisible();
  await target.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect.poll(() => target.evaluate(node => {
    const { left, width, top, bottom } = node.getBoundingClientRect();
    return [top + 2, bottom - 2].every(y => node.contains(document.elementFromPoint(left + width / 2, y)));
  })).toBe(true);
  if (name) await target.page().screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function checkForm(page: Page, action: string) {
  const form = page.locator('form').filter({ has: page.getByRole('button', { name: action, exact: true }) });
  await expect(form).toBeVisible();
  await page.evaluate(() => document.fonts.ready);
  const fits = await form.evaluate(node => {
    const parent = node.parentElement?.getBoundingClientRect();
    const { left, right } = node.getBoundingClientRect();
    return parent !== undefined && left >= parent.left - 1 && right <= parent.right + 1
      && left >= 0 && right <= innerWidth && node.scrollWidth <= node.clientWidth + 1;
  });
  expect(fits).toBe(true);
  return form;
}

async function activate(target: Locator, phone: boolean) {
  await reveal(target);
  if (phone) await target.tap();
  else await target.press('Enter');
}

async function inspectRoute(page: Page, phone: boolean) {
  const row = page.getByRole('row').filter({ has: page.getByRole('button', { name: 'photos.example.test', exact: true }) });
  await expect(row.getByText('Name lost', { exact: true })).toBeVisible();
  if (!phone) await expect(row.getByText('Not issued yet', { exact: true })).toBeVisible();
  await page.evaluate(() => document.fonts.ready);
  await reveal(row, 'lost-route');
  await activate(page.getByRole('button', { name: 'Add a route', exact: true }), phone);
  await expect(page.getByRole('group', { name: 'Route settings' })).toBeVisible();
  const name = page.getByLabel('Name', { exact: true });
  await name.fill('draft.example.test');
  await expect(name).toHaveValue('draft.example.test');
  await reveal(name, 'route-draft');
  await activate(page.getByRole('button', { name: 'Cancel', exact: true }), phone);
  await expect(row).toBeVisible();
  await expect(page.getByRole('group', { name: 'Route settings' })).toHaveCount(0);
  await activate(page.getByRole('group', { name: 'Lists of Routes' }).getByRole('button', { name: 'Domains', exact: true }), phone);
  await activate(page.getByRole('link', { name: 'Another DNS provider' }), phone);
}

async function tabToRefresh(page: Page, refresh: Locator) {
  await page.getByRole('button', { name: 'Prepare manual connection' }).focus();
  await page.keyboard.press(process.platform === 'darwin' && test.info().project.name === 'webkit' ? 'Alt+Tab' : 'Tab');
  await expect(refresh).toBeFocused();
  await expect(refresh).toHaveCSS('outline-style', 'solid');
}

for (const [width, theme] of [[390, 'dark'], [1280, 'light']] as const) {
  test.describe('Manual zone recovery at ' + String(width) + 'px', () => {
    const phone = width === 390;
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });

    test('recover a failed zone list and review pending proof without submitting a draft', async ({ page, hub, watch }) => {
      const feed = await fixture(page);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/hosting/routes');
      await inspectRoute(page, phone);
      const zones = page.getByRole('region', { name: 'Manual zones' });
      const refresh = zones.getByRole('button', { name: 'Refresh' });
      const link = zones.getByRole('link', { name: zone, exact: true });
      await expect(zones.getByRole('alert')).toHaveText(issue);
      await expect(link).toHaveCount(0);
      await expect(zones.getByText('No manual zones selected yet.')).toHaveCount(0);
      expect(feed.reads()).toBe(1);
      if (!phone) await tabToRefresh(page, refresh);
      await checkForm(page, 'Prepare manual connection');
      await reveal(zones, 'zones-failure');
      await activate(refresh, phone);
      await expect(link).toHaveAttribute('href', reviewPath);
      await expect(zones.getByRole('alert')).toHaveCount(0);
      await expect(zones.getByText('Waiting for DNS proof')).toBeVisible();
      if (!phone) await expect(refresh).toBeFocused();
      await checkForm(page, 'Prepare manual connection');
      await reveal(zones, 'zones-recovered');
      await activate(link, phone);
      const review = page.getByRole('region', { name: 'Domain connection review' });
      await expect(review.getByRole('heading', { name: zone, exact: true })).toBeVisible();
      await expect(review.getByText('Waiting for DNS proof')).toBeVisible();
      await expect(review.getByRole('link', { name: 'Configure ingress' })).toHaveAttribute('href', reviewPath + '/ingress');
      await expect(review.getByRole('button', { name: 'Confirm manual zone' })).toHaveCount(0);
      await reveal(review, 'zone-pending');
      expect(feed.reads()).toBe(2);
      expect(feed.selected).toEqual([{ id }]);
      for (const operation of ['AddApplicationRoute', 'PrepareHostingDomain', 'SelectHostingDomainZone']) {
        expect(hub.recording.where({ operation })).toHaveLength(0);
      }
      expect(watch.pageErrors).toEqual([]);
    });

    test('fit the exact proposed DNS zone before confirmation', async ({ page, hub, watch }) => {
      await onOperations(page, ['HostingDomainStatus'], request => request.fulfill({ json: { data: { hostingDomainStatus: {
        id, zone: null, proposedZone: zone, state: 'PENDING_REVIEW', reviewPath, selectedAt: null,
        expiresAt: '2030-05-05T12:30:00Z', lastVerifiedAt: null, account: null, capabilities: [],
        credentialExpiresAt: null, reconnectReason: null,
      } } } }));
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto(reviewPath);
      const field = page.getByRole('textbox', { name: 'DNS zone', exact: true });
      await expect(field).toHaveValue(zone);
      await expect(field).toHaveAttribute('readonly', '');
      const form = await checkForm(page, 'Confirm manual zone');
      await reveal(form, 'zone-confirmation');
      expect(hub.recording.where({ operation: 'SelectHostingDomainZone' })).toHaveLength(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
