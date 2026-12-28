import type { Page } from '@playwright/test';
import inventory from '../../../../../../crates/anima-cli/tests/it/containers/routes.json' with { type: 'json' };
import { onOperations } from '../../../gallery/steps';
import { HUB_ORIGIN } from '../../../synthetic/access';

export const deviceId = 'device-atlas';
export const applicationId = 'app-vaultwarden';
export const destination = 'https://archive.example.test/Guides/Getting-Started?from=mail';
export const app = 'mail-relay-with-a-long-name-for-the-picker';
export const conflict = 'That name is reserved.';

function gate() {
  let resolve!: () => void;
  const promise = new Promise<void>(done => { resolve = done; });
  return { promise, resolve };
}

export async function fixture(page: Page, hosted: boolean) {
  const writes: unknown[] = [];
  let reads = 0;
  const loading = gate();
  const sending = gate();
  const atlas = { id: deviceId, name: 'atlas', ssh: { enabled: true } };
  const list = hosted ? [{ ...inventory.routes[0], deviceId }] : [];
  await page.addInitScript(({ hosted, origin }) => {
    if (hosted) localStorage.setItem('anima.hostedHub', origin);
  }, { hosted, origin: HUB_ORIGIN });
  await onOperations(page, ['ApplicationRoutes'], request => request.fulfill({ json: { data: {
    applicationRoutes: list, devices: { edges: [{ node: atlas }] },
  } } }));
  await onOperations(page, ['RouteMachines'], async request => {
    reads++;
    if (reads === 1) {
      await loading.promise;
      return request.fulfill({ json: { errors: [{ message: 'Inventory unavailable.', extensions: { code: 'CONFLICT' } }] } });
    }
    const edges = [atlas, { ...atlas, id: 'nas', name: 'offline-nas' }].map(node => ({ node }));
    return request.fulfill({ json: { data: { devices: { edges } } } });
  });
  await onOperations(page, ['Containers'], request => {
    if ((request.request().postDataJSON() as { variables: { deviceId: string } }).variables.deviceId !== deviceId) {
      return request.fulfill({ json: { errors: [{ message: 'Offline', extensions: { code: 'CONFLICT' } }] } });
    }
    const ports = ['0.0.0.0:993->443/tcp'];
    if (reads > 2) ports.push('0.0.0.0:1194->80/udp');
    const containers = [{ id: '1'.repeat(64), name: 'mail', managedApplicationId: applicationId, composeProject: app, ports }];
    return request.fulfill({ json: { data: { containers } } });
  });
  await onOperations(page, ['AddApplicationRoute'], async request => {
    const { variables } = request.request().postDataJSON() as { variables: { input: { name: string } } };
    writes.push(variables);
    await sending.promise;
    if (writes.length === 2 && variables.input.name === 'retry.example.test') {
      const route = { ...inventory.routes[0], name: 'retry.example.test', deviceId, applicationId, access: 'PRIVATE',
        port: 993, proof: 'WAITING', failedReads: 0, proofRecordName: null, proofRecordValue: null, certificateNotAfter: null };
      return request.fulfill({ json: { data: { addApplicationRoute: { route, sameSiteAsHub: false } } } });
    }
    return request.fulfill({ json: { errors: [{ message: conflict, extensions: { code: 'CONFLICT' } }] } });
  });
  return { writes, loading, sending };
}
