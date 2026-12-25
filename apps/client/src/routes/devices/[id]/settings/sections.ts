import type { IndexEntry } from '$lib/page/contents/PageIndex.svelte';

/** The groups of the device's Settings tab, in order (D17). */
export const SECTIONS = {
  device: { id: 'device-settings-device', title: 'Device', icon: 'carbon:data-base' },
  monitoring: { id: 'device-settings-monitoring', title: 'Monitoring', icon: 'carbon:activity' },
  power: { id: 'device-settings-power', title: 'Power', icon: 'carbon:power' },
  connections: { id: 'device-settings-connections', title: 'Connections', icon: 'carbon:login' },
  hosting: { id: 'device-settings-hosting', title: 'Hosting', icon: 'carbon:server-dns' },
  sessions: { id: 'device-settings-sessions', title: 'Sessions and files', icon: 'carbon:recently-viewed' },
  web: { id: 'device-settings-web', title: 'Web interfaces', icon: 'carbon:earth' },
} as const satisfies Record<string, IndexEntry>;

/** The entries of the index; a device that nothing can keep awake has no Power section. */
export function indexOf(power: boolean): readonly IndexEntry[] {
  return Object.values(SECTIONS).filter((entry) => power || entry !== SECTIONS.power);
}
