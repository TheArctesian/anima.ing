import type { CloudDevice } from '$lib/desktop/cloud/device';
import type { ThisMachine } from '$lib/desktop/this-machine';
import { VPN_SITE } from '$lib/devices/form/site';
import { enrolAtAddress, type DeviceEnrolment } from '$lib/hosted/this-computer';
import { enrolLinkedDevice, type LinkedDeviceParts } from './enrol-linked-device';

export interface OwnHubComputerParts extends LinkedDeviceParts {
  /** The VPN client's view of this computer; `null` for a hub behind the link (DEF-005). */
  readonly machine: () => Promise<ThisMachine | null>;
  /** The name and system of this computer, as the shell reads them with no VPN. */
  readonly device: () => Promise<CloudDevice | null>;
}

const COMPUTER = 'Computer';

/** Adds the computer the app runs on to a hub of the person, at its VPN address or else at its link address (R-382, R-060). */
export async function enrolComputerOnOwnHub(origin: string, parts: OwnHubComputerParts): Promise<DeviceEnrolment> {
  const machine = await parts.machine();
  if (machine !== null) {
    const name = machine.name.trim() || COMPUTER;
    return enrolAtAddress(parts, VPN_SITE, { name, host: machine.vpnAddress, kind: 'workstation', os: machine.os, tags: [] });
  }
  const computer = await parts.device();
  const name = computer?.computer.trim() || computer?.name || COMPUTER;
  return enrolLinkedDevice(origin, parts, { name, kind: 'workstation', ...(computer === null ? {} : { os: computer.os }) });
}
