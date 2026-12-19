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

/** H224: for a machine with no recent Compose advertisement, the Hub operator acts first while the Hub work switch is off (H176). */
export function advertisementStep(hubWorkOff: boolean, machineId: string): SetupStep {
  return hubWorkOff ? setupSteps(machineId).hubWork : setupSteps(machineId).compose;
}
