import { comparable } from '$lib/hosted/this-computer';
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
  const address = uniqueLinkDevice(devices.value, key)?.address;
  return address ? { address } : 'not-on-the-link';
}

/** A local key must name one endpoint that no other key advertises. */
export function uniqueLinkDevice<T extends { readonly key: string; readonly address: string }>(rows: readonly T[], key: string): T | undefined {
  const matches = rows.filter((row) => row.key === key);
  const selected = matches[0];
  if (!key || !selected?.address || matches.length !== 1) return undefined;
  const host = comparable(selected.address);
  return rows.some((row) => row.key !== key && comparable(row.address) === host) ? undefined : selected;
}
