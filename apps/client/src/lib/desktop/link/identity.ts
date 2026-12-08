import type { Hub } from '$lib/hub/hub';
import { linkApi } from '$lib/link/api';
import { activeLinkKey } from '$lib/link/devices';
import { readLink } from './shell';

export type LinkAddress = { readonly address: string } | 'shell-does-not-read-this-computer' | 'link-list-not-read' | 'not-on-the-link';

/** Match the running link to this hub and its registered device by public key. */
export async function thisLinkAddress(hub: Hub): Promise<LinkAddress> {
  const local = await readLink();
  if (!local.ok) return 'shell-does-not-read-this-computer';
  const key = activeLinkKey(hub.address.origin, local.value);
  if (key === undefined) return 'not-on-the-link';
  const devices = await linkApi(hub).devices();
  if (!devices.ok) return 'link-list-not-read';
  const address = devices.value.find((device) => device.key === key)?.address;
  return address ? { address } : 'not-on-the-link';
}
