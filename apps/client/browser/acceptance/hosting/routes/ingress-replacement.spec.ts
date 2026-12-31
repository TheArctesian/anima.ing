import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });
const connection = '193f1cef-4f9e-4dbf-9f3a-698c57d8a92b';
const expired = '7b764a2e-acd7-4cf1-bd6b-b94be3923420';
const replacement = '7b764a2e-acd7-4cf1-bd6b-b94be3923421';
const ingress = '/hosting/routes/domain/' + connection + '/ingress';
const zone = 'applications.north-regional-development.example.test';
const address = '2606:4700:4700::1111';
const current = {
  id: '7b764a2e-acd7-4cf1-bd6b-b94be3923419', mode: 'MANUAL_DNS', revision: 4, state: 'SELECTED',
  configurationMatches: false, guidanceState: 'PREVIOUS', record: { kind: 'A', value: '1.1.1.1' },
};

function proposal(id: string, state: string) {
  return {
    id, connectionId: connection, zone, mode: 'MANUAL_DNS', state, record: { kind: 'AAAA', value: address },
    revision: null, expectedRevision: current.revision, digest: '3'.repeat(64), reviewPath: ingress + '/' + id,
    configurationMatches: true, guidanceState: 'PROPOSED',
    expiresAt: id === expired ? '2020-05-05T12:30:00Z' : '2099-05-05T12:30:00Z',
  };
}

async function fixture(page: Page) {
  const reads: unknown[] = [];
  const preparations: unknown[] = [];
  await onOperations(page, ['HostingIngressInspect'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { connection: string; request: string | null } };
    reads.push(variables);
    // Between preparation and opening the review, the requester loses access.
    const request = variables.request;
    const hostingDomainIngress = {
      connectionId: connection, zone, current,
      proposal: request === null ? null : proposal(request, request === expired ? 'EXPIRED' : 'REQUESTER_UNAVAILABLE'),
      modes: [
        { mode: 'MANUAL_DNS', available: true, reason: null },
        { mode: 'PUBLIC_ORIGIN', available: false, reason: 'PUBLIC_PROBE_REVIEW_REQUIRED' },
        { mode: 'CLOUDFLARE_TUNNEL', available: false, reason: 'PROVIDER_SCOPE_REVIEW_REQUIRED' },
      ],
      dnsProof: 'PENDING', originReachability: 'UNKNOWN', certificate: 'UNKNOWN', serving: 'UNKNOWN',
    };
    return route.fulfill({ json: { data: { hostingDomainIngress } } });
  });
  await onOperations(page, ['HostingIngressPrepare'], route => {
    preparations.push((route.request().postDataJSON() as { variables: unknown }).variables);
    return route.fulfill({ json: { data: { prepareHostingDomainIngress: proposal(replacement, 'PENDING_REVIEW') } } });
  });
  return { reads, preparations };
}

async function reveal(target: Locator, name?: string) {
  await expect(target).toBeVisible();
  await target.page().evaluate(() => document.fonts.ready);
  await target.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect.poll(() => target.evaluate(node => {
    const { top, bottom, left, right } = node.getBoundingClientRect();
    return node.scrollWidth <= node.clientWidth + 1 && left >= 0 && right <= innerWidth &&
      [top + 2, bottom - 2].every(y => node.contains(document.elementFromPoint((left + right) / 2, y)));
  })).toBe(true);
  if (name) await target.page().screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function activate(target: Locator, phone: boolean, name?: string) {
  if (!phone) {
    const tab = process.platform === 'darwin' && test.info().project.name === 'webkit' ? 'Alt+Tab' : 'Tab';
    for (let step = 0; step < 48; step++) {
      if (await target.evaluate(node => node === document.activeElement)) break;
      await target.page().keyboard.press(tab);
    }
    await expect(target).toBeFocused();
    await expect(target).not.toHaveCSS('outline-style', 'none');
  }
  await reveal(target, name);
  if (phone) await target.tap();
  else await target.page().keyboard.press('Enter');
}

async function blocked(panel: Locator, reason: string, name: string) {
  await expect(panel.getByRole('heading', { name: 'Review manual ingress' })).toBeVisible();
  await expect(panel.getByText(zone, { exact: true })).toBeVisible();
  await expect(panel.locator('[aria-current="step"]')).toContainText('Ingress');
  await expect(panel.getByText('AAAA ' + address, { exact: true })).toBeVisible();
  const warning = panel.getByRole('status').filter({ hasText: 'Prepare a fresh proposal' });
  await expect(warning).toContainText(reason);
  await expect(panel.getByRole('button', { name: 'Confirm manual ingress' })).toHaveCount(0);
  await expect(panel.getByText('Manual guidance selected')).toHaveCount(0);
  await expect(panel.getByText('Pending', { exact: true })).toHaveCount(1);
  await expect(panel.getByText('Unknown', { exact: true })).toHaveCount(3);
  await reveal(warning, name);
  expect(await panel.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
}

for (const [width, theme] of [[390, 'dark'], [1280, 'light']] as const) {
  test.describe('Manual ingress replacement at ' + String(width) + 'px', () => {
    const phone = width === 390;
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });

    test('H116 expired guidance and a missing requester never authorize replacement', async ({ page, hub, watch }) => {
      const feed = await fixture(page);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto(ingress + '/' + expired);
      const panel = page.getByRole('region', { name: 'Manual ingress guidance' });
      await blocked(panel, 'This proposal expired.', 'expired');
      const back = panel.getByRole('link', { name: 'Back to ingress' });
      await expect(back).toHaveAttribute('href', ingress);
      await activate(back, phone);
      await expect(page).toHaveURL(ingress);
      await expect(panel.getByRole('heading', { name: 'Domain ingress' })).toBeVisible();
      await expect(panel.getByText('Previous DNS guidance')).toBeVisible();
      await expect(panel.getByText('A 1.1.1.1', { exact: true })).toBeVisible();
      await expect(panel.getByText('AAAA ' + address)).toHaveCount(0);
      await expect(panel.getByText('The Hub configuration changed.', { exact: false })).toBeVisible();
      await expect(panel.getByRole('link', { name: 'Preview wildcard DNS' })).toHaveCount(0);
      expect(feed.preparations).toEqual([]);
      await activate(panel.getByRole('button', { name: 'Review replacement guidance' }), phone, 'replace');
      await expect(page).toHaveURL(ingress + '/' + replacement);
      await blocked(panel, 'The requester is no longer authorized.', 'requester-lost');
      await expect(panel.getByText('This proposal expired.')).toHaveCount(0);
      await expect(panel.getByText('A 1.1.1.1', { exact: true })).toHaveCount(0);
      expect(feed.reads).toEqual([{ connection, request: expired }, { connection, request: null }, { connection, request: replacement }]);
      expect(feed.preparations).toEqual([{ input: { connectionId: connection, mode: 'MANUAL_DNS', expectedRevision: 4 } }]);
      expect(hub.recording.where({ operation: 'HostingIngressSelect' })).toHaveLength(0);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
