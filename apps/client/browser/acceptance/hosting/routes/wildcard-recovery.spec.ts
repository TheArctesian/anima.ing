import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

const connection = '193f1cef-4f9e-4dbf-9f3a-698c57d8a92b';
const ingress = '/hosting/routes/domain/' + connection + '/ingress';
const zone = 'example.test';
const record = { kind: 'A', value: '192.0.2.1' };
const mismatches = {
  connection: { connectionId: 'd36cb9d8-5357-4683-a9d6-20121b24490e' },
  revision: { ingressRevision: 1 },
  zone: { zone: 'another.test' },
};

async function fixture(page: Page, mismatch: keyof typeof mismatches | 'previous') {
  let revision = 2;
  const previous = mismatch === 'previous';
  const reads: unknown[] = [];
  await onOperations(page, ['HostingIngressInspect'], route => route.fulfill({ json: { data: { hostingDomainIngress: {
    connectionId: connection, zone, proposal: null, modes: [],
    current: { id: '6b764a2e-acd7-4cf1-bd6b-b94be3923420', state: 'SELECTED', mode: 'MANUAL_DNS', revision,
      record, configurationMatches: !previous, guidanceState: previous ? 'PREVIOUS' : 'SELECTED' },
    dnsProof: 'PENDING', originReachability: 'UNKNOWN', certificate: 'UNKNOWN', serving: 'UNKNOWN',
  } } } }));
  await onOperations(page, ['HostingWildcardPreview'], route => {
    reads.push((route.request().postDataJSON() as { variables: unknown }).variables);
    const stale = revision === 2;
    return route.fulfill({ json: { data: { hostingDomainWildcardPreview: {
      connectionId: connection, zone, ingressRevision: revision, digest: (stale ? 'a' : 'b').repeat(64),
      state: 'DESIRED_RECORD', action: 'PREVIEW_ONLY', ...(stale && !previous ? mismatches[mismatch] : {}),
      desired: { owner: '*.example.test', ...record, ttlSeconds: null },
      evidence: { ownership: 'PENDING', wildcard: 'UNKNOWN', apex: 'UNKNOWN', explicitRecords: 'UNKNOWN',
        delegation: 'UNKNOWN', originReachability: 'UNKNOWN', certificateCoverage: 'UNKNOWN', serving: 'UNKNOWN' },
    } } } });
  });
  return { reads, revise: () => { revision = 3; } };
}

for (const [width, mismatch] of [[320, 'connection'], [390, 'zone'], [1280, 'revision']] as const) {
  const phone = width < 768;
  test.describe(`H117 at ${width}px`, () => {
    test.use({ signedIn: true, hasTouch: phone, viewport: { width, height: width === 320 ? 640 : 844 } });

    test(`discard a wildcard preview for a different ${mismatch} and re-read the current selection`, async ({ page, hub, watch }, info) => {
      await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 320 ? 'dark' : 'light');
      const { reads, revise } = await fixture(page, mismatch);
      const activate = (action: Locator) => phone ? action.tap() : action.press('Enter');
      const open = page.getByRole('link', { name: 'Preview wildcard DNS' });
      const panel = page.getByRole('region', { name: 'Wildcard DNS preview' });
      const desired = panel.getByRole('region', { name: 'Desired record' });
      const back = panel.getByRole('link', { name: 'Back to ingress' });
      await page.goto(ingress);
      await activate(open);
      await expect(panel).toBeVisible();
      await expect(panel.getByRole('status')).toHaveCount(0);
      if (phone) expect((await back.boundingBox())?.height).toBeGreaterThanOrEqual(44);
      await expect(panel.getByRole('alert')).toContainText('current ingress');
      await expect(desired).toHaveCount(0);
      await expect(panel).not.toContainText('192.0.2.1');
      await expect(panel.locator('summary')).toHaveCount(0);
      await page.screenshot({ path: info.outputPath('mismatch.png'), scale: 'css' });
      expect(reads).toEqual([{ connection, revision: 2 }]);
      revise();
      await activate(back);
      await expect(page).toHaveURL(ingress);
      await activate(open);
      await expect(desired).toContainText('*.example.test');
      await expect(desired).toContainText('192.0.2.1');
      await expect(desired).toContainText('Preview only');
      await expect(panel.getByText('Pending', { exact: true })).toHaveCount(1);
      await expect(panel.getByText('Unknown', { exact: true })).toHaveCount(7);
      await expect(panel.getByRole('button')).toHaveCount(0);
      await page.screenshot({ path: info.outputPath('verified.png'), scale: 'css' });
      const reference = panel.locator('summary');
      if (phone) {
        expect((await reference.boundingBox())?.height).toBeGreaterThanOrEqual(44);
        await reference.tap();
      } else {
        await back.focus();
        await page.keyboard.press(info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
        await expect(reference).toBeFocused();
        await page.keyboard.press('Enter');
        await expect(reference).toBeFocused();
        expect(await reference.evaluate(node => node.matches(':focus-visible'))).toBe(true);
      }
      const facts = panel.locator('details dl');
      await expect(facts.getByText('3', { exact: true })).toBeVisible();
      await expect(facts).toContainText('b'.repeat(64));
      await facts.scrollIntoViewIfNeeded();
      await page.screenshot({ path: info.outputPath('reference.png'), scale: 'css' });
      expect(await panel.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
      expect(reads).toEqual([{ connection, revision: 2 }, { connection, revision: 3 }]);
      for (const operation of ['HostingIngressPrepare', 'HostingIngressSelect']) {
        expect(hub.recording.where({ operation })).toHaveLength(0);
      }
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

test.describe('H117 saved preview', () => {
  test.use({ signedIn: true, viewport: { width: 320, height: 640 }, hasTouch: true });

  test('review previous manual guidance before requesting a wildcard', async ({ page, watch }, info) => {
    const { reads } = await fixture(page, 'previous');
    await page.goto(ingress + '/preview');
    const panel = page.getByRole('region', { name: 'Wildcard DNS preview' });
    await expect(panel.getByRole('alert')).toContainText('Review manual ingress');
    await expect(panel.getByRole('region', { name: 'Desired record' })).toHaveCount(0);
    await page.screenshot({ path: info.outputPath('previous.png'), scale: 'css' });
    await panel.getByRole('link', { name: 'Back to ingress' }).tap();
    await expect(page.getByText('Previous DNS guidance', { exact: true })).toBeVisible();
    await expect(page.getByRole('button', { name: 'Review replacement guidance' })).toBeVisible();
    await expect(page.getByRole('link', { name: 'Preview wildcard DNS' })).toHaveCount(0);
    expect(reads).toEqual([]);
    expect(watch.pageErrors).toEqual([]);
  });
});
