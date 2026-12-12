import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type BrowserContext } from '@playwright/test';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { HEIGHT, MODES, storedSettings } from '../../shots';

const CONNECTION = '193f1cef-4f9e-4dbf-9f3a-698c57d8a92b';
const INGRESS = `/hosting/routes/domain/${CONNECTION}/ingress`;
const REVIEW = `${INGRESS}/preview`;
const FOLDER = fileURLToPath(new URL('../../../../gallery-shots/hosting/', import.meta.url));

async function manualFixture(context: BrowserContext): Promise<() => void> {
  const hub = await installSyntheticHub(context);
  await hub.signIn();
  let revision = 2;
  let record: { kind: 'A'; value: string } | null = { kind: 'A', value: '8.8.8.8' };
  await context.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const wire = route.request().postDataJSON() as { query: string; variables?: Record<string, unknown> };
    if (wire.query.includes('query HostingIngressInspect')) {
      await route.fulfill({ json: { data: { hostingDomainIngress: {
        connectionId: CONNECTION, zone: 'example.test',
        current: { id: 'd36cb9d8-5357-4683-a9d6-20121b24490e', state: 'SELECTED', mode: 'MANUAL_DNS', revision,
          record, configurationMatches: true, guidanceState: 'SELECTED' },
        proposal: null, modes: [{ mode: 'MANUAL_DNS', available: true, reason: null }],
        dnsProof: 'PENDING', originReachability: 'UNKNOWN', certificate: 'UNKNOWN', serving: 'UNKNOWN',
      } } } });
    } else if (wire.query.includes('query HostingWildcardPreview')) {
      expect(wire.variables).toEqual({ connection: CONNECTION, revision });
      await route.fulfill({ json: { data: { hostingDomainWildcardPreview: {
        connectionId: CONNECTION, zone: 'example.test', ingressRevision: revision, digest: 'b'.repeat(64),
        state: record === null ? 'TARGET_UNCONFIGURED' : 'DESIRED_RECORD', action: 'PREVIEW_ONLY',
        desired: record === null ? null : { owner: '*.example.test', ...record, ttlSeconds: null },
        evidence: { ownership: 'PENDING', wildcard: 'UNKNOWN', apex: 'UNKNOWN', explicitRecords: 'UNKNOWN',
          delegation: 'UNKNOWN', originReachability: 'UNKNOWN', certificateCoverage: 'UNKNOWN', serving: 'UNKNOWN' },
      } } } });
    } else {
      expect(wire.query).not.toMatch(/mutation\s+(\w*Ingress|\w*Wildcard)/u);
      await route.fallback();
    }
  });
  return () => { record = null; revision++; };
}

for (const mode of MODES.filter((each) => !each.dyslexic && (each.width === 1280 || each.width === 390))) {
  test.describe(`hosting-wildcard-${mode.folder}`, () => {
    test.skip(process.env['GALLERY_CODE_SHELL'] !== '1', 'The pictures of Hosting are made only when asked.');
    test.use({ viewport: { width: mode.width, height: HEIGHT }, colorScheme: mode.theme });
    test.beforeAll(() => mkdirSync(`${FOLDER}${mode.folder}`, { recursive: true }));

    test('H117 the desired wildcard has no measured DNS record or execution', async ({ page }) => {
      await page.context().addInitScript((settings) => {
        for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
      }, storedSettings(mode));
      const replaceSelection = await manualFixture(page.context());
      await page.goto(`${HUB_ORIGIN}${INGRESS}`);
      await page.getByRole('link', { name: 'Preview wildcard DNS' }).click();
      await expect(page).toHaveURL(`${HUB_ORIGIN}${REVIEW}`);
      const preview = page.getByRole('region', { name: 'Wildcard DNS preview' });
      await expect(preview.getByText('*.example.test', { exact: true })).toBeVisible();
      await expect(preview.getByText('Unspecified', { exact: true })).toBeVisible();
      await expect(preview.getByText('Pending', { exact: true })).toHaveCount(1);
      await expect(preview.getByText('Unknown', { exact: true })).toHaveCount(7);
      await expect(preview.getByRole('button', { name: /Apply|Approve/u })).toHaveCount(0);
      expect(await preview.evaluate((node) => node.scrollWidth <= node.clientWidth)).toBe(true);
      await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}/domain-wildcard-desired.png` });
      replaceSelection();
      await page.reload();
      await expect(preview.getByText('Target unconfigured.', { exact: false })).toBeVisible();
      await expect(preview.getByText('*.example.test', { exact: true })).toHaveCount(0);
      await page.screenshot({ animations: 'disabled', path: `${FOLDER}${mode.folder}/domain-wildcard-unconfigured.png` });
    });
  });
}
