import type { Machine } from '$lib/hosting/api';
import { LINUX_ONLY, advertisementNext } from '$lib/hosting/readiness/advertisement';
import { setupSteps, type SetupStep } from '$lib/hosting/readiness/steps';

const SSH_CODES: ReadonlySet<string> = new Set(['SSH_DISABLED', 'SSH_CREDENTIAL_MISSING', 'SSH_HOST_KEY_NOT_ACCEPTED']);

/**
 * H224: the H69 setup step of the same machine that can correct a Docker read that the Catalogue could not make.
 * The SSH settings correct an SSH block. The connection check and the machine owner correct an `UNAVAILABLE` or
 * `CONFLICT` read (H176, Section 4.4). No setup step corrects a refused credential, a recipe or a Hub fault.
 */
export function readStep(code: string, machineId: string): SetupStep | null {
  if (SSH_CODES.has(code)) return setupSteps(machineId).ssh;
  return code === 'UNAVAILABLE' || code === 'CONFLICT' ? setupSteps(machineId).docker : null;
}

/** H224: the H69 guidance for a machine with no recent Compose advertisement. */
interface AdvertisementGuide {
  readonly step: SetupStep | null;
  /** A limit of Hosting on this machine that no owner can correct now (H227). */
  readonly limit: string | null;
}

const NOT_LISTED = { ok: true, value: [] } as const;

/**
 * H224: the guidance of Hosting readiness (`advertisementNext`, H176 and H227) for a machine that is not on the recent
 * Compose list. The Hub operator acts first while the Hub work switch is off; else the machine owner of a Linux record
 * acts. A record that is not Linux gets no machine-owner step and the Linux-only limit.
 */
export function advertisementGuide(machine: Pick<Machine, 'id' | 'os' | 'work'>): AdvertisementGuide {
  const next = advertisementNext(machine, NOT_LISTED);
  const steps = setupSteps(machine.id);
  let step: SetupStep | null = null;
  if (next.hubWorkOff) step = steps.hubWork;
  else if (next.machineOwner) step = steps.compose;
  return { step, limit: next.linuxOnly ? LINUX_ONLY : null };
}
