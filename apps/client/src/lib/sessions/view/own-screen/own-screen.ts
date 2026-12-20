import { currentComputerHost } from '$lib/devices/atlas/current-computer';
import { devicesApi } from '$lib/devices/client';
import { comparable } from '$lib/hosted/this-computer';
import type { Hub } from '$lib/hub/hub';
import { capabilities } from '$lib/platform/platform';

/** A device as the check reads it: the address the hub uses for it, and the address it last reported. */
export interface CheckedDevice {
  readonly host: string;
  readonly ip?: string | null | undefined;
}

/** Whether `device` is the computer whose address is `here`, in the form of `comparable` (TRL-008). */
export function isThisComputer(device: CheckedDevice, here: string | null): boolean {
  if (here === null) return false;
  const ip = device.ip ?? '';
  return comparable(device.host) === here || (ip !== '' && comparable(ip) === here);
}

export interface OwnScreenParts {
  /** This computer's address on the hub: its link address, else its VPN address (`currentComputerHost`). */
  readonly here: () => Promise<string | null>;
  readonly device: (id: string) => Promise<CheckedDevice | null>;
}

/** Each read that fails says "not this computer", so the session opens as before. */
export async function showsOwnScreen(parts: OwnScreenParts, deviceId: string): Promise<boolean> {
  try {
    const [here, device] = await Promise.all([parts.here(), parts.device(deviceId)]);
    return device !== null && isThisComputer(device, here);
  } catch {
    return false;
  }
}

/**
 * The check of the desktop app before a display session (TRL-008); none where the shell cannot read this computer.
 * A device whose host is a local name or a LAN address of this computer is not found: the hub knows this computer
 * by its link or VPN address only.
 */
export function ownScreenCheck(hub: Hub): ((deviceId: string) => Promise<boolean>) | undefined {
  if (!capabilities().thisMachine) return undefined;
  const parts: OwnScreenParts = {
    here: () => currentComputerHost(hub),
    device: async (id) => {
      const read = await devicesApi(hub).get(id);
      return read.ok ? read.value : null;
    },
  };
  return (deviceId) => showsOwnScreen(parts, deviceId);
}
