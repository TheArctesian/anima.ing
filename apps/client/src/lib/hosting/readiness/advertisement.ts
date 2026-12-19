import type { OperatingSystem } from '$lib/hub/generated/graphql';
import type { HubResult } from '$lib/hub/hub';
import type { Machine } from '../api';
import type { ApplyTarget } from '../compose/api';
import type { ToolProbe } from './api';

/** The words of `anima hosting setup` and its MCP tool (H227). H62 removes the limit for a Mac. */
export const LINUX_ONLY = 'Hosting takes container work only from Linux machines now.';

/** The operating system that decides the Compose step of the machine owner (H227). */
type KnownOs = 'linux' | 'not-linux' | 'unknown';

/**
 * The Hub keeps container work by the operating system of the claim, which K1 does not give. The daemon reports its tool
 * inventory from the same build as its claims, so that row comes first. Without it (none sent, not read yet or refused),
 * the Hub's device record counts, except its default Other, which is never set from a claim.
 */
function knownOs(record: OperatingSystem | undefined, tools: HubResult<ToolProbe | null> | null): KnownOs {
  if (tools?.ok === true && tools.value !== null) return tools.value.os === 'linux' ? 'linux' : 'not-linux';
  if (record === 'LINUX') return 'linux';
  return record === undefined || record === 'OTHER' ? 'unknown' : 'not-linux';
}

/** What the Compose advertisement row of one machine adds once the Hub has answered (H176, H227). */
export interface AdvertisementNext {
  /** The Hub work switch is off, so the Hub lists no advertisement and its operator acts first. */
  readonly hubWorkOff: boolean;
  /** The step "Machine owner · Check Hosting and the applications program on this machine." */
  readonly machineOwner: boolean;
  /** The words of {@link LINUX_ONLY}: in place of the step when the machine is not Linux, beside it when its system is unknown. */
  readonly linuxOnly: boolean;
}

/** A machine on the Compose list was claimed from Linux (`save_said` in the Hub), so it has no step and no limit. */
export function advertisementNext(
  machine: Pick<Machine, 'id' | 'os' | 'work'>,
  targets: HubResult<readonly ApplyTarget[]> | null,
  tools: HubResult<ToolProbe | null> | null,
): AdvertisementNext {
  const listed = targets?.ok === true && targets.value.some((target) => target.id === machine.id);
  const missing = targets?.ok === true && !listed;
  const hubWorkOff = machine.work?.onInHub === false;
  const known = knownOs(machine.os, tools);
  const machineOwner = missing && !hubWorkOff && known !== 'not-linux';
  const linuxOnly = known === 'not-linux' ? targets !== null && !listed : known === 'unknown' && machineOwner;
  return { hubWorkOff: missing && hubWorkOff, machineOwner, linuxOnly };
}
