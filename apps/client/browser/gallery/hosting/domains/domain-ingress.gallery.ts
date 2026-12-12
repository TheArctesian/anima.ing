import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type BrowserContext } from '@playwright/test';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings } from '../../shots';

const ZONE_ID = '193f1cef-4f9e-4dbf-9f3a-698c57d8a92b';
const PROPOSAL_ID = '7b764a2e-acd7-4cf1-bd6b-b94be3923420';
const DOMAIN = `/hosting/routes/domain/${ZONE_ID}`;
const REVIEW = `${DOMAIN}/ingress/${PROPOSAL_ID}`;
const DIGEST = '1'.repeat(64);
const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/hosting/', import.meta.url));

async function ingressFixture(context: BrowserContext): Promise<() => void> {
  const hub = await installSyntheticHub(context);
  await hub.signIn();
  let selected = false;
  let matches = true;
  const zone = {
    id: ZONE_ID, zone: 'example.test', proposedZone: 'example.test', state: 'PENDING_DNS_PROOF',
    expiresAt: '2030-05-05T12:30:00Z', reviewPath: DOMAIN, selectedAt: '2030-05-05T12:01:00Z',
    lastVerifiedAt: null, account: null, capabilities: [], credentialExpiresAt: null, reconnectReason: null,
  };
  const proposal = () => ({
    id: PROPOSAL_ID, connectionId: ZONE_ID, zone: zone.zone, mode: 'MANUAL_DNS', record: null,
    state: selected ? 'SELECTED' : 'PENDING_REVIEW', revision: selected ? 1 : null,
    expectedRevision: null, digest: DIGEST, reviewPath: REVIEW, expiresAt: zone.expiresAt, configurationMatches: matches,
    guidanceState: matches ? (selected ? 'SELECTED' : 'PROPOSED') : 'PREVIOUS',
  });
  await context.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const wire = route.request().postDataJSON() as { query: string; variables?: Record<string, unknown> };
    if (wire.query.includes('query HostingDomainStatus')) {
      await route.fulfill({ json: { data: { hostingDomainStatus: zone } } });
    } else if (wire.query.includes('query HostingIngressInspect')) {
      await route.fulfill({ json: { data: { hostingDomainIngress: {
        connectionId: ZONE_ID, zone: zone.zone,
        modes: [
          { mode: 'MANUAL_DNS', available: true, reason: null },
          { mode: 'PUBLIC_ORIGIN', available: false, reason: 'PUBLIC_PROBE_REVIEW_REQUIRED' },
          { mode: 'CLOUDFLARE_TUNNEL', available: false, reason: 'PROVIDER_SCOPE_REVIEW_REQUIRED' },
        ],
        proposal: wire.variables?.['request'] === PROPOSAL_ID ? proposal() : null, current: selected ? proposal() : null,
        dnsProof: 'PENDING', originReachability: 'UNKNOWN', certificate: 'UNKNOWN', serving: 'UNKNOWN',
      } } } });
    } else if (wire.query.includes('mutation HostingIngressPrepare')) {
      expect(wire.variables).toEqual({ input: { connectionId: ZONE_ID, mode: 'MANUAL_DNS', expectedRevision: null } });
      await route.fulfill({ json: { data: { prepareHostingDomainIngress: proposal() } } });
    } else if (wire.query.includes('mutation HostingIngressSelect')) {
      expect(wire.variables).toEqual({ input: { connectionId: ZONE_ID, requestId: PROPOSAL_ID, digest: DIGEST, expectedRevision: null } });
      selected = true;
      await route.fulfill({ json: { data: { selectHostingDomainIngress: proposal() } } });
    } else {
      await route.fallback();
    }
  });
  return () => { matches = false; };
}

for (const mode of MODES.filter((each) => !each.dyslexic && (each.width === 1280 || each.width === 390))) {
  test.describe(`hosting-ingress-${mode.folder}`, () => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'The pictures of Hosting are made only when asked.');
    test.use({ viewport: { width: mode.width, height: HEIGHT }, colorScheme: mode.theme });
    test.beforeAll(() => mkdirSync(`${FOLDER}${mode.folder}`, { recursive: true }));

    test('H116 the signed-in browser confirms manual guidance and detects configuration drift', async ({ page }) => {
      await page.context().addInitScript((settings) => {
        for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
      }, storedSettings(mode));
      const drift = await ingressFixture(page.context());
      await page.goto(`${HUB_ORIGIN}${DOMAIN}`);
      await page.getByRole('link', { name: 'Configure ingress' }).click();
      await expect(page.getByRole('heading', { name: 'Domain ingress' })).toBeVisible();
      await expect(page.getByText('Provider scope review pending')).toBeVisible();
      await page.getByRole('button', { name: 'Prepare manual ingress' }).click();
      await expect(page).toHaveURL(`${HUB_ORIGIN}${REVIEW}`);
      await expect(page.getByText('Target unconfigured')).toBeVisible();
      if (mode.width === 390) {
        const guidance = page.getByRole('region', { name: 'Manual ingress guidance' });
        await expect(guidance).toBeVisible();
        expect(await guidance.evaluate((node) => node.scrollWidth <= node.clientWidth)).toBe(true);
      }
      await page.mouse.move(5, HEIGHT - 5);
      await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}/domain-ingress-review.png` });
      await page.getByRole('button', { name: 'Confirm manual ingress' }).click();
      await expect(page.getByText('Manual guidance selected')).toBeVisible();
      await expect(page.getByText('Unknown', { exact: true })).toHaveCount(3);
      await expect(page.getByText('Configure an eligible public Hub address before adding a record.', { exact: false })).toBeVisible();
      await page.mouse.move(5, HEIGHT - 5);
      await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}/domain-ingress-selected.png` });
      drift();
      await page.reload();
      await expect(page.getByText('Previous DNS guidance')).toBeVisible();
      await expect(page.getByText('Review new guidance before adding a record.', { exact: false })).toBeVisible();
      await expect(page.getByText('Configure an eligible public Hub address before adding a record.', { exact: false })).toHaveCount(0);
      await expect(page.getByRole('button', { name: 'Confirm manual ingress' })).toHaveCount(0);
      await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}/domain-ingress-previous.png` });
      await page.getByRole('link', { name: 'Back to ingress' }).click();
      await expect(page.getByText('Previous DNS guidance')).toBeVisible();
      await expect(page.getByRole('button', { name: 'Review replacement guidance' })).toBeVisible();
    });
  });
}
