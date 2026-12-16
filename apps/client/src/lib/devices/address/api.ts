import { graphql } from '$lib/hub/generated';
import type { DeviceHostsQuery, DeviceNamesQuery } from '$lib/hub/generated/graphql';
import type { Hub, HubError, HubResult } from '$lib/hub/hub';

const DeviceHosts = graphql(`
  query DeviceHosts($after: String) {
    devices(first: 200, after: $after) {
      pageInfo {
        hasNextPage
        endCursor
      }
      edges {
        node {
          id
          name
          host
          metricsSource
        }
      }
    }
  }
`);

const DeviceKinds = graphql(`
  query DeviceKinds($after: String) {
    devices(first: 200, after: $after) {
      pageInfo { hasNextPage endCursor }
      edges { node { host kind } }
    }
  }
`);

export function readDeviceKinds(hub: Hub) {
  return readDevices((after) => hub.request(DeviceKinds, { after }));
}

const DeviceNames = graphql(`
  query DeviceNames($after: String) {
    devices(first: 200, after: $after) {
      pageInfo { hasNextPage endCursor }
      edges { node { id name } }
    }
  }
`);

type DeviceHost = DeviceHostsQuery['devices']['edges'][number]['node'];

type DeviceName = DeviceNamesQuery['devices']['edges'][number]['node'];
const MAX_DEVICE_PAGES = 50;

/** A partial device list can omit the target (R-060). */
const DEVICES_INCOMPLETE: HubError = {
  code: 'malformed',
  message: 'The hub did not list every device.',
};

export function readHosts(hub: Hub): Promise<HubResult<readonly DeviceHost[]>> {
  return readDevices((after) => hub.request(DeviceHosts, { after }));
}

export function readDeviceNames(hub: Pick<Hub, 'request'>): Promise<HubResult<readonly DeviceName[]>> {
  return readDevices((after) => hub.request(DeviceNames, { after }));
}

interface DevicePage<Node> {
  readonly devices: {
    readonly edges: readonly { readonly node: Node }[];
    readonly pageInfo: { readonly hasNextPage: boolean; readonly endCursor?: string | null };
  };
}

async function readDevices<Node>(
  read: (after: string | null) => Promise<HubResult<DevicePage<Node>>>,
): Promise<HubResult<readonly Node[]>> {
  const devices: Node[] = [];
  let after: string | null = null;
  for (let page = 0; page < MAX_DEVICE_PAGES; page += 1) {
    const result = await read(after);
    if (!result.ok) return result;
    const { edges, pageInfo } = result.value.devices;
    devices.push(...edges.map((edge) => edge.node));
    if (!pageInfo.hasNextPage) return { ok: true, value: devices };
    after = pageInfo.endCursor ?? null;
    if (after === null) return { ok: false, error: DEVICES_INCOMPLETE };
  }
  return { ok: false, error: DEVICES_INCOMPLETE };
}
