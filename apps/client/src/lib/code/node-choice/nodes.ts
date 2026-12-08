import type { OperatingSystem, Status } from '$lib/hub/generated/graphql';

/** A device of the hub, as the chooser reads it: its `os` and `status` (TH182). */
export interface NodeDevice {
  readonly id: string;
  readonly name: string;
  readonly os: OperatingSystem;
  readonly status: Status;
}

/** This computer: its name when the shell gave one, and its system. */
export interface HereNode {
  readonly name: string | null;
  readonly os: OperatingSystem;
}

export interface NodeChoice {
  readonly id: string;
  readonly name: string;
  readonly os: OperatingSystem;
  readonly here: boolean;
  /** The state dot: only a node that is down is red. */
  readonly state: 'up' | 'down';
  /** A node that is down cannot be chosen. */
  readonly choosable: boolean;
}

/** The id of the entry for this computer in the list. */
export const HERE_ID = 'here';

/** The system of this computer from `navigator.platform`. */
export function osOfPlatform(platform: string): OperatingSystem {
  const text = platform.toLowerCase();
  if (text.startsWith('mac')) return 'MACOS';
  if (text.startsWith('win')) return 'WINDOWS';
  if (text.includes('linux') || text.includes('x11')) return 'LINUX';
  return 'OTHER';
}

/**
 * The list of the chooser: this computer first, then the nodes that are up, then the ones that are down, each group by name.
 * The device that has the name of this computer is this computer, so it is not listed twice.
 */
export function nodeChoices(here: HereNode, devices: readonly NodeDevice[]): readonly NodeChoice[] {
  const self = here.name?.toLowerCase() ?? null;
  const others = devices
    .filter((device) => device.name.toLowerCase() !== self)
    .map((device): NodeChoice => {
      const down = device.status === 'DOWN';
      return { id: device.id, name: device.name, os: device.os, here: false, state: down ? 'down' : 'up', choosable: !down };
    })
    .sort((a, b) => Number(b.choosable) - Number(a.choosable) || a.name.localeCompare(b.name));
  return [{ id: HERE_ID, name: here.name ?? 'This computer', os: here.os, here: true, state: 'up', choosable: true }, ...others];
}
