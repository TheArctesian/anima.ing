import type { Page, Route } from '@playwright/test';
import { ENTRIES } from '../../../../src/lib/catalogue/fixtures/entries';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { expect } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';

export const SAMPLE = 'synthetic-example-only-1234567890';
export const ADDRESS = HUB_ORIGIN + '/fixture-app/';
const machine = { name: 'nas', id: DEVICE_IDS.nas, status: 'UP', metricsSource: 'DAEMON', readings: null };
const ssh = { enabled: true, credentialStored: true, hostKey: { algorithm: 'test' } };
const base = ENTRIES.find(row => row.id === 'owntracks-recorder');
if (!base) throw new Error('Missing test recipe');
const entry = {
  ...base,
  composeFile: 'services:\n  app:\n    image: example/app\n    ports:\n      - target: 80\n        published: 443\n',
  hostingRevision: 'example-revision', digests: [],
};
const apply = { id: 'synthetic-apply', applicationId: 'synthetic-application', deviceId: machine.id, state: 'queued', reason: null, health: null };

function request(route: Route) {
  const { query, variables } = route.request().postDataJSON() as { query: string; variables: unknown };
  const answer = (data: unknown) => route.fulfill({ json: { data } });
  const fail = () => route.fulfill({ json: { errors: [{ message: 'Synthetic read failed.', extensions: { code: 'CONFLICT' } }] } });
  return { query, variables, answer, fail };
}

export async function installFixture(page: Page, status: 'initial-error' | 'interrupted' = 'initial-error') {
  let writes = 0;
  let statusReads = 0;
  let plans = 0;
  let release!: () => void;
  const hold = new Promise<void>(resolve => { release = resolve; });
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query, variables, answer, fail } = request(route);
    if (query.includes('query HostingMachines')) return answer({ devices: {
      edges: [{ node: { ...machine, ssh } }], pageInfo: { hasNextPage: false, endCursor: null },
    } });
    if (query.includes('query Containers')) return answer({ containers: [] });
    if (query.includes('query CatalogueEntries')) return answer({ catalogueEntries: [entry] });
    if (query.includes('query CatalogueHardware') || query.includes('query HostingMachineTools')) return answer({ capabilities: [] });
    if (query.includes('mutation CatalogueInstallEntry')) {
      expect(variables).toEqual({ entryId: entry.id, deviceId: machine.id, digest: null });
      writes++;
      return answer({ installCatalogueEntry: { refusal: null, reason: null, apply,
        shownOnce: [{ variable: 'ADMIN_PASSWORD', label: 'Admin password', value: SAMPLE }] } });
    }
    if (query.includes('query CatalogueInstallApply')) {
      expect(variables).toEqual({ id: apply.id });
      statusReads++;
      if (status === 'interrupted' && statusReads === 1) {
        return answer({ applicationApply: { ...apply, state: 'running' } });
      }
      if (statusReads <= (status === 'interrupted' ? 3 : 1)) return fail();
      return answer({ applicationApply: { ...apply, state: 'done', health: 'healthy' } });
    }
    if (query.includes('query CatalogueAddresses')) {
      expect(variables).toEqual({ id: machine.id });
      return answer({ device: { webInterfaces: [
        { id: 'fixture', label: 'fixture', url: ADDRESS },
        { id: 'other', label: 'other', url: 'https://fixture.invalid:9999/' },
      ] } });
    }
    return route.fallback();
  });
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query, variables, answer, fail } = request(route);
    if (query.includes('query CataloguePlanRecipe')) {
      expect(variables).toEqual({ id: entry.id });
      plans++;
      if (plans === 1) { await hold; return fail(); }
      return answer({ catalogueEntry: plans === 3 ? { ...entry, composeFile: '' } : entry });
    }
    if (query.includes('query CataloguePlanMachine')) {
      expect(variables).toEqual({ id: machine.id });
      return answer({ device: { ...machine, os: 'Linux', ssh: plans === 4 ? { ...ssh, enabled: false } : ssh } });
    }
    if (query.includes('query CataloguePlanWork')) return answer({ device: { id: machine.id, work: null } });
    if (query.includes('query CataloguePlanForm')) return answer({ catalogueEntry: null });
    if (query.includes('query CataloguePlanTargets')) return answer({ applicationApplyTargets: [] });
    if (query.includes('query CataloguePlanInventory')) return answer({ containers: plans === 2
      ? [{ name: 'other-app', ports: ['0.0.0.0:443->80/tcp', 'unreadable->80/tcp'] }] : [] });
    return route.fallback();
  });
  return { release, counts: () => ({ writes, statusReads, plans }) };
}
