import type { HubResult } from '$lib/hub/hub';
import type { Machine } from '../api';
import type { ApplyTarget } from '../compose/api';

/** The words of `anima hosting setup` and its MCP tool (H227). H62 removes the limit for a Mac. */
export const LINUX_ONLY = 'Hosting takes container work only from Linux machines now.';

/** What the Compose advertisement row of one machine adds once the Hub has answered (H176, H227). */
export interface AdvertisementNext {
  /** The Hub work switch is off, so the Hub lists no advertisement and its operator acts first. */
  readonly hubWorkOff: boolean;
  /** The step "Machine owner · Check Hosting and the applications program on this machine." */
  readonly machineOwner: boolean;
  /** The words of {@link LINUX_ONLY}. */
  readonly linuxOnly: boolean;
}

/**
 * The Hub keeps container work only from a claim from Linux. K1 gives the operating system of the device record, not
 * of the claim, so a record that is not Linux gets no machine-owner step. A listed machine claimed from Linux.
 */
export function advertisementNext(machine: Pick<Machine, 'id' | 'os' | 'work'>, targets: HubResult<readonly ApplyTarget[]> | null): AdvertisementNext {
  const listed = targets?.ok === true && targets.value.some((target) => target.id === machine.id);
  const missing = targets?.ok === true && !listed;
  const hubWorkOff = machine.work?.onInHub === false;
  const linux = machine.os === 'LINUX';
  return { hubWorkOff: missing && hubWorkOff, machineOwner: missing && !hubWorkOff && linux, linuxOnly: targets !== null && !listed && !linux };
}
