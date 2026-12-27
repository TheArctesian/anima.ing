import { expect, type Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../../synthetic/access';

export const MACHINE = '0190a000-0000-7000-8002-000000000012';
const APPLICATION = '0190a000-0000-7000-8002-000000000014';
const REQUEST = '0190a000-0000-7000-8002-000000000011';
export const OPERATION = '0190a000-0000-7000-8002-000000000013';
export const ENTRY = 'relay';
const DIGEST = 'a'.repeat(64);
const REVISION = 'b'.repeat(64);
export const PATH = `/hosting/catalogue/overrides/${REQUEST}`;
const PROPOSAL = {
  entryId: ENTRY, deviceId: MACHINE, recipeRevision: REVISION,
  changes: [
    { slot: 'local-port', value: { publishedPort: 41001 } },
    { slot: 'display-enabled', value: { environmentBoolean: true } },
  ],
};

function port(publishedPort: number) {
  return { __typename: 'CatalogueOverridePortValue', service: 'relay', publishedPort, containerPort: 8080, protocol: 'TCP', bindScope: 'LOOPBACK_IPV4' };
}
function flag(enabled: boolean) {
  return { __typename: 'CatalogueOverrideBooleanValue', enabled };
}
const RECIPE = { id: ENTRY, name: 'Relay', version: '1.2', hostingRevision: REVISION, overrideSlots: [
  { id: 'local-port', label: 'Loopback host port', kind: 'PUBLISHED_PORT', minimum: 8000, maximum: 42000, choices: [], default: port(8080) },
  { id: 'display-enabled', label: 'Display details', kind: 'ENVIRONMENT_BOOLEAN', minimum: null, maximum: null, choices: [], default: flag(false) },
] };
const PLAN = {
  digest: DIGEST, entryId: ENTRY, entryName: RECIPE.name, entryVersion: RECIPE.version, recipeRevision: REVISION,
  deviceId: MACHINE, deviceName: 'Atlas Lab', imageDigests: [`sha256:${'c'.repeat(64)}`],
  effective: [
    { slot: 'local-port', label: 'Loopback host port', default: port(8080), effective: port(41001) },
    { slot: 'display-enabled', label: 'Display details', default: flag(false), effective: flag(true) },
  ],
};
export const ADMISSION_TIME = Date.parse('2026-12-11T20:10:05.000Z');

export async function overrideFixture(page: Page, reviewPath?: (key: string) => Promise<string>) {
  const operations: string[] = [];
  let checkedAt = 0;
  let approved = false;
  const pending = {
    id: REQUEST, revision: 1, expiresAt: new Date(ADMISSION_TIME + 600_000).toISOString(), state: 'PENDING_REVIEW',
    blocker: 'OPERATOR_APPROVAL_REQUIRED', reviewPath: PATH, applicationId: APPLICATION, plan: PLAN,
    jobId: null, jobState: null, health: null, outcome: null,
  };
  function current() {
    return {
      ...pending,
      ...(approved ? { state: 'QUEUED', blocker: null, jobId: OPERATION, jobState: 'DONE', health: 'NO_CHECK' } : {}),
      admission: checkedAt === 0
        ? { state: 'NOT_CHECKED', reason: null, readAt: null, expiresAt: null }
        : { state: 'CHECKED', reason: null, readAt: new Date(checkedAt).toISOString(), expiresAt: new Date(checkedAt + 45_000).toISOString() },
    };
  }
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const body = route.request().postDataJSON() as { query: string; variables: Record<string, unknown> };
    if (body.query.includes('query CatalogueOverrideRecipe')) {
      await route.fulfill({ json: { data: { catalogueEntry: RECIPE } } });
    } else if (body.query.includes('query HostingApplyTargets')) {
      await route.fulfill({ json: { data: { applicationApplyTargets: [{ id: MACHINE, name: 'Atlas Lab' }] } } });
    } else if (body.query.includes('query PreviewCatalogueOverride')) {
      operations.push('preview');
      expect(body.variables).toEqual({ input: PROPOSAL });
      await route.fulfill({ json: { data: { catalogueOverridePlan: PLAN } } });
    } else if (body.query.includes('mutation PrepareCatalogueOverride')) {
      operations.push('prepare');
      const { input } = body.variables as { input: { idempotencyKey: string } };
      expect(input).toEqual({ proposal: PROPOSAL, planDigest: DIGEST, idempotencyKey: expect.stringMatching(/^[0-9a-f-]{36}$/) });
      const receipt = current();
      if (reviewPath) receipt.reviewPath = await reviewPath(input.idempotencyKey);
      await route.fulfill({ json: { data: { prepareCatalogueOverride: receipt } } });
    } else if (body.query.includes('query CatalogueOverrideReview')) {
      expect(body.variables).toEqual({ id: REQUEST });
      await route.fulfill({ json: { data: { catalogueOverrideReview: current() } } });
    } else if (body.query.includes('mutation CheckCatalogueOverride')) {
      operations.push('check');
      expect(body.variables).toEqual({ id: REQUEST, revision: 1 });
      checkedAt = await page.evaluate(() => Date.now());
      await route.fulfill({ json: { data: { checkCatalogueOverrideAdmission: current() } } });
    } else if (body.query.includes('mutation ApproveCatalogueOverride')) {
      operations.push('approve');
      expect(body.variables).toEqual({ input: { id: REQUEST, revision: 1, planDigest: DIGEST, totpCode: '123456' } });
      approved = true;
      await route.fulfill({ json: { data: { approveCatalogueOverride: { ...current(), applicationId: "foreign-application" } } } });
    } else {
      await route.fallback();
    }
  });
  return operations;
}
