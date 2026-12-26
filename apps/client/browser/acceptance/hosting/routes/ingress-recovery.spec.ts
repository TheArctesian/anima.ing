import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { onOperations } from '../../../gallery/steps';

const connection = '193f1cef-4f9e-4dbf-9f3a-698c57d8a92b';
const request = '7b764a2e-acd7-4cf1-bd6b-b94be3923420';
const reviewPath = `/hosting/routes/domain/${connection}/ingress/${request}`;
const input = { connectionId: connection, requestId: request, digest: '1'.repeat(64), expectedRevision: 2 };
const proposal = {
  id: request, connectionId: connection, zone: 'example.test', mode: 'MANUAL_DNS', reviewPath,
  record: { kind: 'A', value: '192.0.2.1' }, digest: input.digest, expectedRevision: input.expectedRevision,
  expiresAt: '2030-05-05T12:30:00Z', configurationMatches: true, state: 'PENDING_REVIEW', guidanceState: 'PROPOSED', revision: null,
};
const selected = { ...proposal, state: 'SELECTED', guidanceState: 'SELECTED', revision: 3 };

const mismatched = [
  { ...selected, digest: '2'.repeat(64) },
  { ...selected, expectedRevision: 1 },
  { ...selected, record: { kind: 'A', value: '192.0.2.99' } },
];

for (const width of [320, 1280]) {
  const phone = width === 320;
  test.describe(`H116 at ${width}px`, () => {
    test.use({ signedIn: true, hasTouch: phone, viewport: { width, height: 844 } });
    test('recover uncertain manual ingress by reading the same proposal before any further write', async ({ page, watch }, info) => {
      await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), phone ? 'dark' : 'light');
      const { writes, reads, release } = await interceptIngress(page, phone);
      await page.goto(reviewPath);
      const panel = page.getByRole('region', { name: 'Manual ingress guidance' });
      const confirm = panel.getByRole('button', { name: 'Confirm manual ingress' });
      const retry = panel.getByRole('button', { name: 'Read proposal again' });
      const activate = (control: typeof confirm) => phone ? control.tap() : control.press('Enter');
      const success = panel.getByText('Manual guidance selected', { exact: true });
      const alert = panel.getByRole('alert');
      await expect(panel).toContainText('192.0.2.1');
      if (!phone) await tabToConfirm(page, panel, confirm, info.project.name);
      await activate(confirm);
      try {
        await expect(confirm).toHaveAttribute('aria-busy', 'true');
        await expect(confirm).toBeDisabled();
        if (!phone) await page.keyboard.press('Enter');
      } finally {
        release();
      }
      await expect(alert).toContainText('could not confirm');
      await expect(success).toHaveCount(0);
      await expect(panel).not.toContainText('192.0.2.99');
      await expect(confirm).toHaveCount(0);
      if (!phone) {
        await expect(retry).toBeFocused();
        await expect(retry).toHaveCSS('outline-style', 'solid');
      } else expect((await retry.boundingBox())?.height).toBeGreaterThanOrEqual(44);
      expect(await panel.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
      await page.screenshot({ path: info.outputPath('unconfirmed.png') });
      await activate(retry);
      await expect(alert).toContainText('Ingress is unavailable.');
      for (let i = 0; i < mismatched.length; i++) {
        await activate(retry);
        await expect.poll(() => reads.length).toBe(i + 3);
        await expect(retry).toBeEnabled();
        await expect(alert).toContainText('could not confirm');
        await expect(success).toHaveCount(0);
        await expect(panel).not.toContainText('192.0.2.99');
      }
      await activate(retry);
      await expect(alert).toHaveCount(0);
      if (!phone) {
        await expect(confirm).toBeFocused();
        expect(writes).toEqual([{ input }]);
        await activate(confirm);
      }
      await expect(success).toBeVisible();
      await expect(panel).toContainText('192.0.2.1');
      await expect(panel.getByRole('button')).toHaveCount(0);
      expect(reads).toEqual(Array.from({ length: 3 + mismatched.length }, () => ({ connection, request })));
      expect(writes).toEqual(phone ? [{ input }] : [{ input }, { input }]);
      await page.screenshot({ path: info.outputPath('confirmed.png') });
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

async function interceptIngress(page: Page, phone: boolean) {
  const reads: unknown[] = [];
  const writes: unknown[] = [];
  let release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  await onOperations(page, ['HostingIngressInspect'], route => {
    reads.push((route.request().postDataJSON() as { variables: unknown }).variables);
    if (reads.length === 2) return route.fulfill({ json: {
      errors: [{ message: 'Ingress is unavailable.', extensions: { code: 'UNAVAILABLE' } }],
    } });
    const result = mismatched[reads.length - 3] ?? (reads.length > 2 && phone ? selected : proposal);
    return route.fulfill({ json: { data: { hostingDomainIngress: {
      connectionId: connection, zone: proposal.zone, modes: [], current: null, proposal: result,
      dnsProof: 'PENDING', originReachability: 'UNKNOWN', certificate: 'UNKNOWN', serving: 'UNKNOWN',
    } } } });
  });
  await onOperations(page, ['HostingIngressSelect'], async route => {
    writes.push((route.request().postDataJSON() as { variables: unknown }).variables);
    await held;
    const foreign = { ...selected, ...(phone ? { connectionId: request } : { id: connection }) };
    return route.fulfill({ json: { data: { selectHostingDomainIngress: writes.length === 1 ? foreign : selected } } });
  });
  return { writes, reads, release };
}

async function tabToConfirm(page: Page, panel: Locator, confirm: Locator, engine: string) {
  await panel.getByRole('link', { name: 'Back to ingress' }).focus();
  await page.keyboard.press(engine === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
  await expect(confirm).toBeFocused();
}
