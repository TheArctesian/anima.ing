// What the hub knows of one live session that the client cannot measure: the path to the device, its network and
// its relay, and the device's round trip (RA-067, TRL-005). An older hub refuses the fields; the path is then Unknown.
import { getContext, setContext } from 'svelte';
import { graphql } from '$lib/hub/generated';
import type { QualityPreset, SessionNetwork, SessionPath } from '$lib/hub/generated/graphql';
import type { Hub } from '$lib/hub/hub';

const LiveSessionRoutes = graphql(`
  query LiveSessionRoutes($first: Int) {
    sessions(live: true, first: $first) {
      edges {
        node {
          id
          deviceId
          quality {
            path
            network
            relay
            deviceRoundTripMs
          }
        }
      }
    }
  }
`);

const DeviceQualityPreset = graphql(`
  query DeviceQualityPreset($id: ID!) {
    device(id: $id) {
      qualityPreset
    }
  }
`);

/** The most live sessions that one question reads; a session past them has an Unknown path. */
const LIVE_SESSIONS = 100;

export interface SessionRoute {
  readonly deviceId: string | undefined;
  readonly path: SessionPath | undefined;
  readonly network: SessionNetwork | undefined;
  /** From the link or the VPN: data, shown as text only. */
  readonly relay: string | undefined;
  /** From the link (LNK-019); Unknown while the link gives none. */
  readonly deviceRoundTripMs: number | undefined;
}

/** The hub calls of the quality view; a failure is an Unknown answer, never an error on screen. */
export interface QualityPort {
  route(sessionId: string): Promise<SessionRoute | undefined>;
  /** The device's own preset (RA-069), which a session starts with. */
  preset(deviceId: string): Promise<QualityPreset | undefined>;
}

export function qualityPort(hub: Pick<Hub, 'request'>): QualityPort {
  return {
    route: async (sessionId) => {
      const result = await hub.request(LiveSessionRoutes, { first: LIVE_SESSIONS });
      if (!result.ok) return undefined;
      const node = result.value.sessions.edges.find((edge) => edge.node.id === sessionId)?.node;
      if (node === undefined) return undefined;
      return {
        deviceId: node.deviceId ?? undefined,
        path: node.quality?.path ?? undefined,
        network: node.quality?.network ?? undefined,
        relay: node.quality?.relay ?? undefined,
        deviceRoundTripMs: node.quality?.deviceRoundTripMs ?? undefined,
      };
    },
    preset: async (deviceId) => {
      const result = await hub.request(DeviceQualityPreset, { id: deviceId });
      return result.ok ? (result.value.device?.qualityPreset ?? undefined) : undefined;
    },
  };
}

const KEY = Symbol('session quality');

/** The parent of the session panes gives the port; a view without it shows the path as Unknown. */
export function provideQualityPort(port: QualityPort): void {
  setContext(KEY, port);
}

export function useQualityPort(): QualityPort | undefined {
  return getContext<QualityPort | undefined>(KEY);
}
