import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type BrowserContext } from '@playwright/test';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings } from '../../shots';

const ID = '193f1cef-4f9e-4dbf-9f3a-698c57d8a92b';
const REVIEW = `/hosting/routes/domain/${ID}`;
const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/hosting/', import.meta.url));

async function domainFixture(context: BrowserContext): Promise<void> {
  const hub = await installSyntheticHub(context);
  await hub.signIn();
  let selected = false;
  const connection = () => ({
    id: ID, zone: selected ? 'example.test' : null, proposedZone: 'example.test',
    state: selected ? 'PENDING_DNS_PROOF' : 'PENDING_REVIEW',
    expiresAt: '2030-05-05T12:30:00Z', reviewPath: REVIEW, selectedAt: null,
    lastVerifiedAt: null, account: null, capabilities: [], credentialExpiresAt: null, reconnectReason: null,
  });
  await context.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const payload = route.request().postDataJSON() as { query: string; variables?: Record<string, unknown> };
    if (payload.query.includes('query HostingDomainZones')) {
      await route.fulfill({ json: { data: { hostingDomainZones: selected ? [connection()] : [] } } });
    } else if (payload.query.includes('mutation PrepareHostingDomain')) {
      expect(payload.variables).toEqual({ input: { provider: 'MANUAL', zone: 'example.test' } });
      await route.fulfill({ json: { data: { prepareHostingDomainConnection: connection() } } });
    } else if (payload.query.includes('query HostingDomainStatus')) {
      await route.fulfill({ json: { data: { hostingDomainStatus: connection() } } });
    } else if (payload.query.includes('mutation SelectHostingDomainZone')) {
      expect(payload.variables).toEqual({ id: ID, zone: 'example.test' });
      selected = true;
      await route.fulfill({ json: { data: { selectHostingDomainZone: connection() } } });
    } else {
      await route.fallback();
    }
  });
}

for (const mode of MODES.filter((each) => !each.dyslexic && each.width === 1280)) {
  test.describe(`hosting-domain-${mode.folder}`, () => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'The pictures of Hosting are made only when asked.');
    test.use({ viewport: { width: mode.width, height: HEIGHT }, colorScheme: mode.theme });
    test.beforeAll(() => mkdirSync(`${FOLDER}${mode.folder}`, { recursive: true }));

    test('H115 prepares and confirms the exact manual zone in the Hub browser', async ({ page }) => {
      await page.context().addInitScript((settings) => {
        for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
      }, storedSettings(mode));
      await domainFixture(page.context());
      await page.goto(`${HUB_ORIGIN}/hosting/routes`);
      await page.getByRole('group', { name: 'Lists of Routes' }).getByRole('button', { name: 'Domains', exact: true }).click();
      await page.getByRole('link', { name: 'Another DNS provider' }).click();
      await expect(page.getByRole('heading', { name: 'Connect a domain' })).toBeVisible();
      await page.getByRole('textbox', { name: 'DNS zone (optional)' }).fill('example.test');
      await page.getByRole('button', { name: 'Prepare manual connection' }).click();
      await expect(page).toHaveURL(`${HUB_ORIGIN}${REVIEW}`);
      await expect(page.getByRole('textbox', { name: 'DNS zone' })).toHaveValue('example.test');
      await expect(page.getByRole('textbox', { name: 'DNS zone' })).toHaveAttribute('readonly', '');
      await page.mouse.move(5, HEIGHT - 5);
      await page.screenshot({ path: `${FOLDER}${mode.folder}/domain-review.png` });
      if (mode.theme === 'dark') {
        await page.setViewportSize({ width: 390, height: 844 });
        const form = page.getByRole('region', { name: 'Domain connection review' });
        await expect(form.getByRole('button', { name: 'Confirm manual zone' })).toBeVisible();
        const width = await form.evaluate((element) => element.getBoundingClientRect().right);
        expect(width).toBeLessThanOrEqual(390);
        mkdirSync(`${FOLDER}dark-390`, { recursive: true });
        await page.screenshot({ path: `${FOLDER}dark-390/domain-review.png` });
        await page.setViewportSize({ width: mode.width, height: HEIGHT });
      }
      await page.getByRole('button', { name: 'Confirm manual zone' }).click();
      await expect(page.getByRole('region', { name: 'Domain connection review' }).getByRole('status')).toContainText('Waiting for DNS proof');
      await page.mouse.move(5, HEIGHT - 5);
      await page.screenshot({ path: `${FOLDER}${mode.folder}/domain-pending-proof.png` });
      await page.getByRole('link', { name: 'Back to Connect a domain' }).click();
      await expect(page.getByRole('link', { name: 'example.test' })).toHaveAttribute('href', REVIEW);
    });
  });
}
