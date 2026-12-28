import type { Page, Route } from '@playwright/test';
import { DEVICE_IDS } from '../../screens';
import { onOperations } from '../../../gallery/steps';

const deviceId = DEVICE_IDS.gpuBox;
const applicationId = '0190a000-0000-7000-8002-0000000000a1';
export const machine = '/hosting/machines/' + deviceId;
export const input = { applicationId, volumes: false, images: false };

const member = {
  id: 'a'.repeat(64), name: 'mosaic-web', managedApplicationId: applicationId, image: 'example.invalid/mosaic:1',
  composeProject: 'mosaic', composeProjectState: 'RUNNING', state: 'RUNNING', health: 'HEALTHY',
  actionsAvailable: true, status: '', ports: [], createdAt: null,
  composeService: null, composeWorkingDir: null, composeFiles: [],
  composeAdopted: false, composeAdoptedWorkingDir: null, composeAdoptedFiles: [],
};
const reference = { applicationId, deviceId, name: 'Mosaic site', id: 'route1' };
const receipt = { ...input, id: '0190a000-0000-7000-8002-000000000099', deviceId, state: 'queued', reason: null, removed: null };
const error = (route: Route) => route.fulfill({ json: { errors: [{ message: 'Temporarily unavailable.', extensions: { code: 'CONFLICT' } }] } });

async function inventory(page: Page, unmanaged: boolean) {
  const containers = unmanaged ? [{ ...member, managedApplicationId: null }] : [member];
  const node = { id: deviceId, name: 'gpu-box', host: 'lab.example.invalid', os: 'LINUX', status: 'UP',
    metricsSource: 'DAEMON', readings: null, metricsStale: false, work: null,
    ssh: { enabled: true, credentialStored: true, hostKey: { __typename: 'HostKey', algorithm: 'ssh-ed25519' } } };
  const devices = { edges: [{ node }], pageInfo: { hasNextPage: false, endCursor: null } };
  await onOperations(page, ['HostingMachines'], route => route.fulfill({ json: { data: { devices } } }));
  await onOperations(page, ['Containers'], route => route.fulfill({ json: { data: { containers } } }));
}

export async function removal(page: Page, mode: 'managed' | 'lost' | 'mismatch' | 'unmanaged' | 'empty' | 'retry' | 'refused' | 'images' = 'managed') {
  const extras = mode === 'refused' || mode === 'images';
  const queued = extras ? { ...receipt, volumes: mode === 'refused', images: true } : receipt;
  const mismatch = mode === 'mismatch';
  let release: (() => void) | undefined;
  const pending = new Promise<void>(resolve => { release = resolve; });
  const requests: unknown[] = [];
  const reads: unknown[] = [];
  let members = 0;
  let routes = 0;
  await inventory(page, mode === 'unmanaged');
  await onOperations(page, ['HostingRemovalMembers'], async route => {
    members++;
    if (mode === 'retry') {
      if (members <= 2) return error(route);
      if (members === 3) await pending;
    }
    if (mode === 'empty') return route.fulfill({ json: { data: { containers: [] } } });
    if (mode === 'managed' && members === 1) {
      await pending;
      return error(route);
    }
    const other = { ...member, managedApplicationId: 'other', id: 'b'.repeat(64), name: 'other-web' };
    return route.fulfill({ json: { data: { containers: [member, other] } } });
  });
  await onOperations(page, ['HostingRemovalRoutes'], route => {
    routes++;
    if (!extras && !mismatch && mode !== 'lost' && mode !== 'retry' && routes === 1) return error(route);
    const foreign = { ...reference, id: 'route2', name: 'Other site', deviceId: 'other' };
    const applicationRoutes = routes === 2 ? [reference, foreign] : [];
    return route.fulfill({ json: { data: { applicationRoutes } } });
  });
  await onOperations(page, ['HostingQueueRemoval'], async route => {
    const body = route.request().postDataJSON() as { variables: unknown };
    requests.push(body.variables);
    if (mode === 'lost') {
      await pending;
      return route.abort('failed');
    }
    const queueApplicationRemove = mismatch ? { ...receipt, volumes: true } : queued;
    return route.fulfill({ json: { data: { queueApplicationRemove } } });
  });
  await onOperations(page, ['HostingRemovalStatus'], route => {
    const body = route.request().postDataJSON() as { variables: unknown };
    reads.push(body.variables);
    if (extras) {
      if (reads.length === 1) return error(route);
      const applicationRemove = mode === 'refused'
        ? { ...queued, state: 'refused', reason: 'not_at_machine' }
        : { ...queued, state: 'done', removed: { containers: { count: 1 }, networks: { count: 1 }, volumes: null, images: { count: 2 } } };
      return route.fulfill({ json: { data: { applicationRemove } } });
    }
    const applicationRemove = reads.length === 1 ? { ...receipt, id: 'different', state: 'done' } :
      { ...receipt, state: 'done', removed: { containers: { count: 1 }, networks: { count: 1 }, volumes: null, images: null } };
    return route.fulfill({ json: { data: { applicationRemove } } });
  });
  return { requests, reads, receiptId: receipt.id, release: () => release?.(), impactReads: () => members };
}
