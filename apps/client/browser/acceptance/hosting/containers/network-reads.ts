import type { Page } from '@playwright/test';
import { expect } from '../../../test-hub';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { DEVICE_IDS } from '../../screens';

export async function failFirstRead(page: Page) {
  let reads = 0;
  let resume!: () => void;
  const hold = new Promise<void>(resolve => { resume = resolve; });
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const wire = route.request().postDataJSON() as { query: string; variables: unknown };
    if (!wire.query.includes('query ContainerNetworks')) return route.fallback();
    expect(wire.variables).toEqual({ deviceId: DEVICE_IDS.nas });
    reads++;
    if (reads > 1) return route.fallback();
    await hold;
    return route.fulfill({ json: { errors: [{ message: 'Network inventory unavailable.', extensions: { code: 'CONFLICT' } }] } });
  });
  return { resume, reads: () => reads };
}

export async function delayFirstRetry(page: Page) {
  let reads = 0;
  let release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const wire = route.request().postDataJSON() as { query: string; variables: unknown };
    if (!wire.query.includes('query ContainerNetworks')) return route.fallback();
    expect(wire.variables).toEqual({ deviceId: DEVICE_IDS.nas });
    const attempt = ++reads;
    if (attempt === 2) await held;
    if (attempt === 2 || attempt === 4) return route.fallback();
    const message = attempt === 1 ? 'First read failed.' : 'Newer read failed.';
    return route.fulfill({ json: { errors: [{ message, extensions: { code: 'CONFLICT' } }] } });
  });
  return { release, reads: () => reads };
}
