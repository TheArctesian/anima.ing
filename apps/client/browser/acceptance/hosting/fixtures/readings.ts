import type { Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import { DEVICE_IDS } from '../../screens';

const application = '0190a000-0000-7000-8002-0000000000a1';
const at = '2026-12-11T20:00:00Z';
const member = (name: string, id: string) => ({
  id: id.repeat(64), name, managedApplicationId: application, composeProject: 'mosaic',
  state: 'RUNNING', status: 'Up', image: 'example.invalid/web:1', health: 'NONE', ports: [],
  actionsAvailable: false, createdAt: null, composeService: null, composeWorkingDir: null,
  composeFiles: [], composeProjectState: 'RUNNING', composeAdopted: null, composeAdoptedWorkingDir: null, composeAdoptedFiles: [],
});

// Keep the inventory identical when one member's capture is missing or older than its peer.
export async function readings(page: Page, sample: 'current' | 'missing' | 'older' | 'partial' | 'limits') {
  const machine = { id: DEVICE_IDS.gpuBox, name: 'atlas', status: 'UP', metricsSource: 'DAEMON', readings: null, ssh: { enabled: true } };
  const inventory = [member('mosaic-web', 'a'), member('mosaic-db', 'b')];
  const limits = sample === 'limits';
  const captures = inventory.map((row, index) => ({
    ...row,
    ports: limits && index === 0 ? ['[2001:db8:ab:cd::1]:18080->8080/tcp', '9000/tcp'] : row.ports,
    usage: sample === 'missing' || (sample === 'partial' && index === 1) ? null : {
      at: index && sample === 'older' ? '2026-12-11T19:00:00Z' : at,
      cpuPercent: index ? 0 : 127.5, memoryBytes: 512 * 1024 ** 2, memoryLimitBytes: limits ? (index ? 256 : 1024) * 1024 ** 2 : null,
    },
  }));
  const pageInfo = { endCursor: null, hasNextPage: false };
  let requests = 0;
  await page.route('**/graphql', async route => {
    const { query } = route.request().postDataJSON() as { query: string };
    const reply = (data: Record<string, unknown>) => route.fulfill({ json: { data } });
    switch (getOperationAST(parse(query))?.name?.value) {
      case 'HostingMachines': return reply({ devices: { edges: [{ node: machine }], pageInfo } });
      case 'HostingApplies': return reply({ applicationApplies: [] });
      case 'HostingApplicationWork': return reply({ applicationWork: { nodes: [], pageInfo } });
      case 'Containers': return reply({ containers: inventory });
      case 'ContainersWithUsage':
        requests += 1;
        return reply({ containers: captures });
      default: return route.fallback();
    }
  });
  return () => requests;
}
