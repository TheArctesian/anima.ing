import { readThisMachineAddresses } from '$lib/desktop/this-machine';
import { currentComputerHost } from '$lib/devices/atlas/current-computer';
import { devicesApi } from '$lib/devices/client';
import { comparable } from '$lib/hosted/this-computer';
import { isOnThisComputer, type Hub } from '$lib/hub/hub';
import { capabilities } from '$lib/platform/platform';

/** A device as the check reads it: the address the hub uses for it, and the address it last reported. */
export interface CheckedDevice {
  readonly host: string;
  readonly ip?: string | null | undefined;
}

/** This computer as the check knows it (TRL-008, TRL-033). */
export interface ThisComputer {
  /** Its address on the hub: its link address, else its VPN address. */
  readonly here: string | null;
  /** The addresses of its network interfaces that are up; none in the web build. */
  readonly addresses: readonly string[];
  /** The hub runs on this computer, so a loopback address or `localhost` is this computer too. */
  readonly localHub: boolean;
}

/** `localhost`, 127.0.0.0/8 and ::1, in the form of `comparable`. */
function isLoopback(host: string): boolean {
  return host === 'localhost' || host === '0:0:0:0:0:0:0:1' || /^127(?:\.\d{1,3}){3}$/.test(host);
}

/**
 * Whether `device` is this computer: its host or its reported address is this computer's address on the hub or an
 * address of one of its interfaces. A loopback address counts only on a hub of this computer: on any other hub it is
 * the hub's own computer.
 */
export function isThisComputer(device: CheckedDevice, computer: ThisComputer): boolean {
  const own = new Set(computer.addresses.map(comparable).filter((address) => !isLoopback(address)));
  if (computer.here !== null) own.add(comparable(computer.here));
  const names = [device.host, device.ip ?? ''].filter((name) => name !== '').map(comparable);
  return names.some((name) => own.has(name) || (computer.localHub && isLoopback(name)));
}

export interface OwnScreenParts {
  /** This computer's address on the hub: its link address, else its VPN address (`currentComputerHost`). */
  readonly here: () => Promise<string | null>;
  /** The addresses of this computer's network interfaces that are up (`readThisMachineAddresses`). */
  readonly addresses: () => Promise<readonly string[]>;
  readonly localHub: boolean;
  readonly device: (id: string) => Promise<CheckedDevice | null>;
}

/** A read of this computer that fails gives nothing; a device that cannot be read is "not this computer". */
export async function showsOwnScreen(parts: OwnScreenParts, deviceId: string): Promise<boolean> {
  const [here, addresses, device] = await Promise.all([
    parts.here().catch(() => null),
    parts.addresses().catch(() => []),
    parts.device(deviceId).catch(() => null),
  ]);
  return device !== null && isThisComputer(device, { here, addresses, localHub: parts.localHub });
}

/**
 * The check of the desktop app before a display session (TRL-008, TRL-033); none where the shell cannot read this
 * computer. A device whose host is a local name of this computer is not found: only addresses are compared.
 */
export function ownScreenCheck(hub: Hub): ((deviceId: string) => Promise<boolean>) | undefined {
  if (!capabilities().thisMachine) return undefined;
  const parts: OwnScreenParts = {
    here: () => currentComputerHost(hub),
    addresses: readThisMachineAddresses,
    localHub: isOnThisComputer(hub.address),
    device: async (id) => {
      const read = await devicesApi(hub).get(id);
      return read.ok ? read.value : null;
    },
  };
  return (deviceId) => showsOwnScreen(parts, deviceId);
}
