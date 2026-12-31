import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const id = '193f1cef-4f9e-4dbf-9f3a-698c57d8a92b';
const reviewPath = '/hosting/routes/domain/' + id;
const conflict = 'That zone is already connected.';
const taken = 'taken.example.test';
const corrected = 'studio.example.test';

async function reviewFixture(page: Page, state: string) {
  const request = {
    id, reviewPath, state, zone: null, proposedZone: null, selectedAt: null, lastVerifiedAt: null,
    account: null, capabilities: [], credentialExpiresAt: null, reconnectReason: null,
    expiresAt: state === 'EXPIRED' ? '2020-01-01T00:00:00Z' : '2030-05-05T12:30:00Z',
  };
  await onOperations(page, ['HostingDomainStatus'], route =>
    route.fulfill({ json: { data: { hostingDomainStatus: request } } }));
  const attempts: unknown[] = [];
  let release!: () => void;
  const hold = new Promise<void>(resolve => { release = resolve; });
  await onOperations(page, ['SelectHostingDomainZone'], async route => {
    attempts.push((route.request().postDataJSON() as { variables: unknown }).variables);
    if (attempts.length === 1) {
      return route.fulfill({ json: { errors: [{ message: conflict, extensions: { code: 'CONFLICT' } }] } });
    }
    await hold;
    const selected = { ...request, state: 'PENDING_DNS_PROOF', zone: corrected, selectedAt: '2030-05-05T12:01:00Z' };
    await route.fulfill({ json: { data: { selectHostingDomainZone: selected } } });
  });
  await page.goto(reviewPath);
  return { attempts, release, review: page.getByRole('region', { name: 'Domain connection review' }) };
}

async function capture(target: Locator, name: string) {
  const page = target.page();
  await page.evaluate(() => document.fonts.ready);
  await target.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(target).toBeInViewport({ ratio: 1 });
  expect(await target.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function checkProof(review: Locator, ingress: Locator) {
  await expect(review.getByRole('heading', { name: corrected, exact: true })).toBeVisible();
  await expect(review.getByRole('status')).toContainText('Waiting for DNS proof');
  await expect(ingress).toHaveAttribute('href', reviewPath + '/ingress');
  await expect(review.getByRole('button', { name: 'Confirm manual zone' })).toHaveCount(0);
  await expect(review.getByRole('alert')).toHaveCount(0);
}

for (const [width, theme] of [[390, 'dark'], [1280, 'light']] as const) {
  test.describe('H115 manual DNS selection at ' + String(width) + 'px', () => {
    const phone = width === 390;
    test.use({ viewport: { width, height: 844 }, hasTouch: phone, colorScheme: theme });
    test.beforeEach(async ({ page }) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    });

    test('retain a rejected zone and submit one corrected selection before showing ingress', async ({ page, watch }) => {
      const { attempts, release, review } = await reviewFixture(page, 'PENDING_REVIEW');
      const field = review.getByRole('textbox', { name: 'DNS zone', exact: true });
      const confirm = review.getByRole('button', { name: 'Confirm manual zone' });
      const ingress = review.getByRole('link', { name: 'Configure ingress' });
      const alert = review.getByRole('alert').filter({ hasText: /\S/ });
      await expect(field).toBeEditable();
      await field.fill(taken);
      if (phone) await confirm.tap();
      else await field.press('Enter');
      await expect(alert).toHaveText(conflict);
      await expect(field).toHaveValue(taken);
      await expect(confirm).toBeEnabled();
      await expect(ingress).toHaveCount(0);
      expect(attempts).toEqual([{ id, zone: taken }]);
      await capture(alert, 'zone-conflict');
      await field.fill(corrected);
      if (phone) await confirm.tap();
      else await field.press('Enter');
      try {
        await expect(confirm).toHaveAttribute('aria-busy', 'true');
        await expect(confirm).toBeDisabled();
        await expect(alert).toHaveCount(0);
        await expect(ingress).toHaveCount(0);
        await field.press('Enter');
        await expect.poll(() => attempts.length).toBe(2);
        await capture(confirm, 'zone-corrected-busy');
      } finally {
        release();
      }
      await checkProof(review, ingress);
      expect(attempts).toEqual([{ id, zone: taken }, { id, zone: corrected }]);
      expect(watch.pageErrors).toEqual([]);
    });

    for (const [state, reason] of [
      ['EXPIRED', 'This connection request expired.'],
      ['REQUESTER_UNAVAILABLE', 'The requester is no longer authorized.'],
    ] as const) {
      test('require a new request without offering zone or ingress actions for ' + state, async ({ page, watch }) => {
        const { attempts, review } = await reviewFixture(page, state);
        const status = review.getByRole('status');
        await expect(status).toHaveText(reason + ' Prepare a new request to continue.');
        await expect(review.getByRole('textbox')).toHaveCount(0);
        await expect(review.getByRole('button', { name: 'Confirm manual zone' })).toHaveCount(0);
        await expect(review.getByRole('link', { name: 'Configure ingress' })).toHaveCount(0);
        const back = review.getByRole('link', { name: 'Back to Connect a domain' });
        await expect(back).toHaveAttribute('href', '/hosting/routes/domain');
        await expect(back).toBeVisible();
        await capture(status, state.toLowerCase());
        expect(attempts).toEqual([]);
        expect(watch.pageErrors).toEqual([]);
      });
    }
  });
}
