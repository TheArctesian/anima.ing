import { graphql } from '$lib/hub/generated';
import { needsNewerHub, type Hub, type HubResult } from '$lib/hub/hub';

const ExpectedOfflineOf = graphql(`
  query ExpectedOfflineOf($id: ID!) {
    device(id: $id) {
      expectedOfflineUntil
    }
  }
`);

/**
 * The hub's `expectedOfflineUntil` of device `id` now (MW-005); `null` also for a device that is gone, and on a hub
 * older than this client, which gives no restart notice (R-790).
 */
export async function readExpectedOffline(hub: Hub, id: string): Promise<HubResult<string | null>> {
  const result = await hub.request(ExpectedOfflineOf, { id });
  if (result.ok) return { ok: true, value: result.value.device?.expectedOfflineUntil ?? null };
  return needsNewerHub(result.error) ? { ok: true, value: null } : result;
}
