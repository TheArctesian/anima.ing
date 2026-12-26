import { expect, type Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import inventory from '../../../../../../../crates/anima-cli/tests/it/containers/applications.json' with { type: 'json' };
import { HUB_ORIGIN } from '../../../../synthetic/access';
export const actor = 'Alexandra Chen · Site Reliability Engineering';
const operations = [
  { id: 'retry', kind: 'UPDATE', state: 'RUNNING', queuedAt: '2026-12-15T13:22:00Z', endedAt: null, reason: null, actorName: 'Sam' },
  { id: 'back', kind: 'BACK', state: 'DONE', queuedAt: '2026-12-15T12:11:00Z', endedAt: '2026-12-15T12:12:00Z', reason: null, actorName: actor },
  { id: 'failed', kind: 'UPDATE', state: 'FAILED', queuedAt: '2026-12-15T12:03:00Z', endedAt: '2026-12-15T12:05:00Z', reason: 'limit_disk', actorName: 'Sam' },
  { id: 'install', kind: 'INSTALL', state: 'DONE', queuedAt: '2026-12-11T09:11:00Z', endedAt: '2026-12-11T09:12:00Z', reason: null, actorName: 'Alex' },
];

export async function activityFixture(page: Page): Promise<void> {
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const request = route.request().postDataJSON() as { query: string; variables: { applicationId?: string } };
    const operation = getOperationAST(parse(request.query))?.name?.value;
    switch (operation) {
      case 'HostingMachines':
        await route.fulfill({ json: { data: { devices: {
          edges: [{ node: { ...inventory.readable, status: 'UP', metricsSource: 'DAEMON', readings: null, ssh: { enabled: true } } }],
          pageInfo: { hasNextPage: false, endCursor: null },
        } } } });
        return;
      case 'Containers':
        await route.fulfill({ json: { data: { containers: inventory.containers.filter((row) => row.managedApplicationId === inventory.managed).map((row) => ({
          ...row, image: 'example.invalid/mosaic:1', actionsAvailable: true, status: '', ports: [], createdAt: null,
          composeService: null, composeWorkingDir: null, composeFiles: [], composeAdopted: false, composeAdoptedWorkingDir: null, composeAdoptedFiles: [],
        })) } } });
        return;
      case 'HostingApplies':
        await route.fulfill({ json: { data: { applicationApplies: [] } } });
        return;
      case 'HostingApplicationWork':
        expect(request.variables.applicationId).toBe(inventory.managed);
        await route.fulfill({ json: { data: { applicationWork: { nodes: operations, pageInfo: { hasNextPage: false } } } } });
        return;
      default:
        await route.fallback();
    }
  });
}
