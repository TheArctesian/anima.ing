import type { OperatingSystem } from '$lib/hub/generated/graphql';
import type { HubResult } from '$lib/hub/hub';
import type { ApplyTarget } from '../compose/api';
import type { ToolProbe } from './api';
import { COMPOSE_STEP } from './steps';

/** The words of `anima hosting setup` and its MCP tool (H227). H62 removes the limit for a Mac. */
export const LINUX_ONLY = 'Hosting takes container work only from Linux machines now.';
const HUB_SWITCH = 'The Hub lists no advertisement while its work setting for this device is off.';
const MACHINE_OWNER = `${COMPOSE_STEP.owner} · ${COMPOSE_STEP.action}`;

/** What the Hub says of one machine for its Compose guidance (H176, H227). Each key is required, so a caller cannot leave one out. */
export interface AdvertisementEvidence {
  /** `device.os` of the Hub's device record. */
  readonly recordOs: OperatingSystem | undefined;
  /** `DeviceCapabilities.os` of the daemon's tool inventory; null when the daemon sent none, it is not read yet or the Hub refused the read. */
  readonly capabilityOs: string | null;
  /** Whether the Hub's Compose list holds the machine; null while it is read, 'refused' when the Hub refused the list. */
  readonly listed: boolean | 'refused' | null;
  /** The Hub's work switch for the machine is off (setDeviceWork). */
  readonly hubWorkOff: boolean;
}

/** One line of the Compose advertisement row, in the order shown. A `limit` stands in place of the machine owner's step, a `note` beside it. */
export interface AdvertisementLine {
  readonly role: 'hub-switch' | 'machine-owner' | 'limit' | 'note';
  readonly text: string;
}

type KnownOs = 'linux' | 'not-linux' | 'unknown';

/** The systems other than Linux that the device record and the tool inventory can name; any other value says nothing. */
const RECORDED_NOT_LINUX: ReadonlySet<string> = new Set(['MACOS', 'WINDOWS', 'IPADOS', 'ANDROID']);
const REPORTED_NOT_LINUX: ReadonlySet<string> = new Set(['macos', 'windows', 'android']);

/**
 * The Hub keeps container work by the operating system of the claim, which K1 does not give. The daemon reports its tool
 * inventory from the same build as its claims, so that comes first. Without it, the Hub's device record counts. Its
 * default Other, which is never set from a claim, and a value that this build does not know leave the system unknown.
 */
function knownOs({ recordOs, capabilityOs }: AdvertisementEvidence): KnownOs {
  if (capabilityOs !== null) return systemOf(capabilityOs, 'linux', REPORTED_NOT_LINUX);
  return recordOs === undefined ? 'unknown' : systemOf(recordOs, 'LINUX', RECORDED_NOT_LINUX);
}

function systemOf(os: string, linux: string, notLinux: ReadonlySet<string>): KnownOs {
  if (os === linux) return 'linux';
  return notLinux.has(os) ? 'not-linux' : 'unknown';
}

/** The whole guidance of the row. A machine on the Compose list was claimed from Linux (`save_said` in the Hub), so it has none. */
export function advertisementGuidance(evidence: AdvertisementEvidence): readonly AdvertisementLine[] {
  const { listed, hubWorkOff } = evidence;
  if (listed === true || listed === null) return [];
  const known = knownOs(evidence);
  const owner = listed === false && !hubWorkOff && known !== 'not-linux';
  const lines: AdvertisementLine[] = [];
  if (listed === false && hubWorkOff) lines.push({ role: 'hub-switch', text: HUB_SWITCH });
  if (owner) lines.push({ role: 'machine-owner', text: MACHINE_OWNER });
  if (known === 'not-linux') lines.push({ role: 'limit', text: LINUX_ONLY });
  else if (known === 'unknown' && owner) lines.push({ role: 'note', text: LINUX_ONLY });
  return lines;
}

/** `listed` from the read of the Hub's Compose list. */
export function listedIn(targets: HubResult<readonly ApplyTarget[]> | null, id: string): AdvertisementEvidence['listed'] {
  if (targets === null) return null;
  return targets.ok ? targets.value.some((target) => target.id === id) : 'refused';
}

/** `capabilityOs` from the read of the daemon tool probe. */
export function reportedOs(tools: HubResult<ToolProbe | null> | null): string | null {
  return tools?.ok === true ? (tools.value?.os ?? null) : null;
}
