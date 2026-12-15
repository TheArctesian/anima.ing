import { readLink } from '$lib/desktop/link/shell';
import { readThisMachine } from '$lib/desktop/this-machine';
import { comparable } from '$lib/hosted/this-computer';
import type { Hub } from '$lib/hub/hub';
import { linkApi } from '$lib/link/api';
import { activeLinkKey } from '$lib/link/devices';

export async function currentComputerHost(hub: Hub): Promise<string | null> {
  const local = await readLink();
  const key = local.ok ? activeLinkKey(hub.address.origin, local.value) : undefined;
  if (key !== undefined) {
    const linked = await linkApi(hub).devices();
    const address = linked.ok ? linked.value.find((device) => device.key === key)?.address : undefined;
    if (address) return comparable(address);
  }
  const machine = await readThisMachine(hub);
  return machine === null ? null : comparable(machine.vpnAddress);
}

export function currentComputerId(
  devices: readonly { readonly id: string; readonly host: string; readonly ip?: string | null }[],
  host: string | null,
): string | null {
  if (host === null) return null;
  const matches = devices.filter((device) => comparable(device.host) === host ||
    (device.ip != null && comparable(device.ip) === host));
  return matches.length === 1 ? matches[0]?.id ?? null : null;
}
