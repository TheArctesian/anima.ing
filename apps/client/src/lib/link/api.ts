import { graphql } from '$lib/hub/generated';
import type { LinkDevicesQuery, LinkRelayQuery } from '$lib/hub/generated/graphql';
import { needsNewerHub, type Hub, type HubResult } from '$lib/hub/hub';

// Own documents (WP-50 F-3): a hub that is not in the link mode fails these only, with UNAVAILABLE.
const LINK_DEVICES = graphql(`
  query LinkDevices {
    linkDevices {
      key
      fingerprint
      name
      address
      path
      relay
      expiresAt
      lastPresent
      streams
      sentBytes
      receivedBytes
      lastHandshake
    }
  }
`);

// Preserve the presence heartbeat for VPN exits on hubs from before LNK-019.
const LINK_PRESENCE = graphql(`
  query LinkDevicesWithPresence {
    linkDevices {
      key
      fingerprint
      name
      address
      path
      relay
      expiresAt
      lastPresent
      streams
    }
  }
`);

const LINK_BASIC = graphql(`
  query LinkDevicesBasic {
    linkDevices {
      key
      fingerprint
      name
      address
      path
      relay
      expiresAt
      streams
    }
  }
`);

const OPEN_EXIT = graphql(`
  mutation OpenInternetExit($target: String!, $caller: String!) {
    openInternetExit(target: $target, caller: $caller)
  }
`);

export async function requestExit(hub: Pick<Hub, 'request'>, target: string, caller: string): Promise<string> {
  const result = await hub.request(OPEN_EXIT, { target, caller }, 45000);
  if (!result.ok) throw new Error('Exit unavailable');
  return result.value.openInternetExit;
}

const LINK_RELAY = graphql(`
  query LinkRelay {
    linkRelay {
      relay {
        name
        nodes
        kind
      }
      next {
        name
        nodes
        kind
      }
      moveStartedAt
    }
  }
`);

const CREATE_LINK_INVITE = graphql(`
  mutation CreateLinkInvite($name: String!) {
    createLinkInvite(name: $name) {
      invite
      expiresAt
    }
  }
`);

const REVOKE_LINK_DEVICE = graphql(`
  mutation RevokeLinkDevice($key: String!) {
    revokeLinkDevice(key: $key)
  }
`);

/** One device the link permits (LNK-004). */
type ListedLinkDevice = LinkDevicesQuery['linkDevices'][number];
/** The members that an older hub does not give are optional (HMD-047, LNK-019). */
type Later = 'lastPresent' | 'sentBytes' | 'receivedBytes' | 'lastHandshake';
export type LinkDevice = Omit<ListedLinkDevice, Later> & Partial<Pick<ListedLinkDevice, Later>>;

/** The relay of the hub's link, and a move that waits (HMD-083). */
export type LinkRelay = LinkRelayQuery['linkRelay'];

/** An invite: shown once, works once, expires (LNK-003). `invite` is a secret: never logged, stored or announced (LOG-007). */
export interface LinkInvite {
  readonly invite: string;
  readonly expiresAt: string;
}

/** The link calls of the hub (FRN-009). */
export interface LinkApi {
  devices(): Promise<HubResult<readonly LinkDevice[]>>;
  relay(): Promise<HubResult<LinkRelay>>;
  invite(name: string): Promise<HubResult<LinkInvite>>;
  /** How many streams the revocation closed. */
  revoke(key: string): Promise<HubResult<number>>;
}

function mapValue<T, U>(result: HubResult<T>, pick: (value: T) => U): HubResult<U> {
  return result.ok ? { ok: true, value: pick(result.value) } : result;
}

async function devices(hub: Pick<Hub, 'request'>): Promise<HubResult<readonly LinkDevice[]>> {
  const current = await hub.request(LINK_DEVICES, {});
  if (current.ok || !needsNewerHub(current.error)) return mapValue(current, (value) => value.linkDevices);
  const presence = await hub.request(LINK_PRESENCE, {});
  if (presence.ok || !needsNewerHub(presence.error)) return mapValue(presence, (value) => value.linkDevices);
  return mapValue(await hub.request(LINK_BASIC, {}), (value) => value.linkDevices);
}

export function linkApi(hub: Pick<Hub, 'request'>): LinkApi {
  return {
    devices: () => devices(hub),
    relay: async () => mapValue(await hub.request(LINK_RELAY, {}), (value) => value.linkRelay),
    invite: async (name) => mapValue(await hub.request(CREATE_LINK_INVITE, { name }), (value) => value.createLinkInvite),
    revoke: async (key) => mapValue(await hub.request(REVOKE_LINK_DEVICE, { key }), (value) => value.revokeLinkDevice),
  };
}
