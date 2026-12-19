import { graphql } from '$lib/hub/generated';
import type { Hub, HubResult } from '$lib/hub/hub';

const ExpectedOfflineOf = graphql(`
  query ExpectedOfflineOf($id: ID!) {
    device(id: $id) {
      expectedOfflineUntil
    }
  }
`);

/** The hub's `expectedOfflineUntil` of device `id` now (MW-005); `null` also for a device that is gone. */
export async function readExpectedOffline(hub: Hub, id: string): Promise<HubResult<string | null>> {
  const result = await hub.request(ExpectedOfflineOf, { id });
  return result.ok ? { ok: true, value: result.value.device?.expectedOfflineUntil ?? null } : result;
}
