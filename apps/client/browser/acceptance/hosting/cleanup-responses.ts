import type { Page } from '@playwright/test';
import { DEVICE_IDS } from '../screens';
import { HUB_ORIGIN } from '../../synthetic/access';

export const receipt = {
  id: '0190a000-0000-7000-8000-000000000107', deviceId: DEVICE_IDS.gpuBox,
  state: 'queued', reason: null, what: ['CONTAINERS', 'IMAGES'], removed: null,
};

export async function mismatchedPoll(page: Page) {
  const submissions: unknown[] = [];
  const reads: string[] = [];
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const request = route.request().postDataJSON() as { query: string; variables: { input?: unknown; id: string } };
    if (request.query.includes('mutation HostingQueuePrune')) {
      submissions.push(request.variables.input);
      return route.fulfill({ json: { data: { queueDockerPrune: receipt } } });
    }
    if (!request.query.includes('query HostingPruneStatus')) return route.fallback();
    reads.push(request.variables.id);
    const dockerPrune = reads.length === 1
      ? { ...receipt, what: ['NETWORKS'], state: 'done', removed: { containers: null, images: null, networks: { count: 7 } } }
      : { ...receipt, state: 'failed', reason: 'busy' };
    return route.fulfill({ json: { data: { dockerPrune } } });
  });
  return { submissions, reads };
}

export async function holdCleanup(page: Page, outcome: string) {
  let release!: () => void;
  const waiting = new Promise<void>(resolve => { release = resolve; });
  const submissions: unknown[] = [];
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const request = route.request().postDataJSON() as { query: string; variables: { input: unknown } };
    if (!request.query.includes('mutation HostingQueuePrune')) return route.fallback();
    submissions.push(request.variables.input);
    await waiting;
    if (outcome === 'timeout') return route.abort();
    if (outcome === 'refusal') {
      return route.fulfill({ json: { errors: [{ message: 'Cleanup refused.', extensions: { code: 'CONFLICT' } }] } });
    }
    return route.fulfill({ json: { data: { queueDockerPrune: { ...receipt, state: 'done' } } } });
  });
  return { release, submissions };
}

export async function holdTokenRead(page: Page) {
  await page.evaluate(() => {
    const bridge = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (command: string, args: unknown) => Promise<unknown> };
    const invoke = bridge.invoke;
    const stalled = new Promise<void>(resolve => window.addEventListener('release-token', () => resolve(), { once: true }));
    bridge.invoke = async (command, args) => {
      if (command === 'access_token_read') {
        bridge.invoke = invoke;
        await stalled;
      }
      return invoke(command, args);
    };
  });
  return () => page.evaluate(() => window.dispatchEvent(new Event('release-token')));
}
