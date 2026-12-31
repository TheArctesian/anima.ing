import { supportsExit } from '$lib/desktop/link/exit';
import { hubIsHosted } from '$lib/hosted/mark';
import type { Hub } from '$lib/hub/hub';
import { type ExitKey, exitKeyOf } from '$lib/vpn/exit-key/exit-key.svelte';

/** Vultr also rents the VPN exits of a desktop computer; a hosted hub has no VPN (ITG-015, R-222). */
export function exitKeyFor(id: string | undefined, hub: Pick<Hub, 'address'>): ExitKey | undefined {
  return id === 'cloud-vultr' && supportsExit() && !hubIsHosted(hub.address.origin) ? exitKeyOf(hub.address.origin) : undefined;
}

/** The offer of the form of Vultr to keep the same key on this computer. */
export function alsoFor(exitKey: ExitKey | undefined) {
  if (exitKey === undefined) return undefined;
  return { label: 'Also use this key for VPN exits on this computer', save: (credentials: Readonly<Record<string, string>>) => exitKey.save(credentials['api_key'] ?? '') };
}
