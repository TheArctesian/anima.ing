import { graphql } from '$lib/hub/generated';
import type { Hub, HubResult } from '$lib/hub/hub';

const SKIP = graphql(`
  mutation HostingSkipUpdate($target: UpdateSkipTarget!, $skipped: String!) {
    skipUpdate(target: $target, skipped: $skipped) { subject skipped }
  }
`);

const UNSKIP = graphql(`
  mutation HostingUnskipUpdate($target: UpdateSkipTarget!) {
    unskipUpdate(target: $target)
  }
`);

/** HOST-056: the skip of one newer image of a tag, a record of the hub; nothing changes on the machine. */
export interface SkipCalls {
  skip(machineId: string, image: string, digest: string): Promise<HubResult<null>>;
  /** True when the hub took a skip back. */
  unskip(machineId: string, image: string): Promise<HubResult<boolean>>;
}

export function skipsApi(hub: Pick<Hub, 'request'>): SkipCalls {
  const target = (deviceId: string, subject: string) => ({ deviceId, kind: 'IMAGE_DIGEST' as const, subject });
  return {
    skip: async (machineId, image, digest) => {
      const result = await hub.request(SKIP, { target: target(machineId, image), skipped: digest });
      return result.ok ? { ok: true, value: null } : result;
    },
    unskip: async (machineId, image) => {
      const result = await hub.request(UNSKIP, { target: target(machineId, image) });
      return result.ok ? { ok: true, value: result.value.unskipUpdate } : result;
    },
  };
}
