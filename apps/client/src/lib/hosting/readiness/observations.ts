import { keychainNeedLine } from '$lib/desktop/daemon/state.svelte';
import type { HubCode, HubError, HubResult } from '$lib/hub/hub';
import type { Machine } from '../api';
import type { ApplyTarget } from '../compose/api';
import type { VersionReport } from './api';
import type { Tally } from '../machines/tallies';

export interface SavedSetup {
  readonly enabled: boolean;
  readonly credentialStored: boolean | null;
  readonly acceptedHostKey: boolean | null;
}

export function setupProblem(setup: SavedSetup | undefined): string | null {
  if (setup?.enabled === false) return 'SSH is turned off for this device.';
  if (setup?.credentialStored === false) return 'Anima holds no SSH credential for this device.';
  if (setup?.acceptedHostKey === false) return 'Anima has no accepted SSH host key for this device.';
  return null;
}

/** H224: the code of the SSH block of a saved setup, as the Catalogue plan gives it; null when nothing blocks the read. */
export function setupBlockCode(setup: SavedSetup | undefined): string | null {
  if (setup?.enabled === false) return 'SSH_DISABLED';
  if (setup?.credentialStored === false) return 'SSH_CREDENTIAL_MISSING';
  if (setup?.acceptedHostKey === false) return 'SSH_HOST_KEY_NOT_ACCEPTED';
  return null;
}

export function savedSetupText(setup: SavedSetup | undefined): string {
  const problem = setupProblem(setup);
  if (problem !== null) return problem;
  return setup?.credentialStored === true && setup.acceptedHostKey === true
    ? 'SSH enabled with a stored credential and accepted host key'
    : 'Saved SSH setup details are unavailable';
}

export function dockerState(machine: Machine, tally: Tally | undefined): string {
  if (setupProblem(machine.setup) !== null || machine.state === 'DOWN') return 'Docker not checked';
  if (tally === undefined || tally.kind === 'reading') return 'Reading Docker';
  return tally.kind === 'counted' ? 'Docker readable' : 'Docker unavailable';
}

export function composeAdvertisement(targets: HubResult<readonly ApplyTarget[]> | null, id: string): string {
  if (targets === null) return 'Reading advertisement';
  if (!targets.ok) return 'Advertisement unavailable';
  return targets.value.some((target) => target.id === id) ? 'Recently advertised' : 'No recent advertisement';
}

/** The same coarse code that the command surfaces for transport failures. */
export function refusalCode(error: HubError): HubCode {
  if (error.code === 'unreachable') return 'UNAVAILABLE';
  if (error.code === 'malformed' || error.code === 'unserved') return 'INTERNAL';
  return error.code;
}

/** H130. Only show K8 evidence from a daemon report the Hub has not marked stale. */
export function versionDetail(report: HubResult<VersionReport> | null): { text: string; code?: string } {
  if (report === null) return { text: 'Reading version…' };
  if (!report.ok) return { text: 'Daemon version unavailable.', code: refusalCode(report.error) };
  const device = report.value;
  if (device === null) return { text: 'Machine unavailable.', code: 'NOT_FOUND' };
  if (device.metricsSource === 'SSH' || device.metricsSource === 'NONE') {
    return { text: device.metricsSource === 'SSH' ? 'This machine reports metrics over SSH.' : 'This machine has no metrics source.', code: 'NON_DAEMON_SOURCE' };
  }
  if (device.metricsSource !== 'DAEMON') return { text: 'Unknown metrics source.', code: 'UNKNOWN_SOURCE' };
  if (device.metricsStale !== false) return { text: 'No fresh daemon report. Refresh after the next report.', code: 'DAEMON_STALE' };
  if (device.daemonVersion === null) return { text: 'No version reported' };
  if (typeof device.daemonVersion !== 'string' || !/^[0-9][0-9A-Za-z.+-]{0,63}$/u.test(device.daemonVersion)) {
    return { text: 'Invalid daemon version.', code: 'INVALID_VERSION' };
  }
  return { text: device.daemonVersion };
}

/**
 * H223, R-364: beside a stale version, the words for the person at the machine whose daemon waits in the Keychain.
 * Only beside `DAEMON_STALE`, the state whose correction it names (T5 of H176); beside a fresh report it shows once that report goes stale, within 25 s.
 * `here` is the device of the computer that shows the panel, when the app knows it.
 */
export function staleNeedLine(report: HubResult<VersionReport> | null, name: string, here: string | null): string | null {
  if (versionDetail(report).code !== 'DAEMON_STALE' || report?.ok !== true || report.value?.daemonNeed !== 'KEYCHAIN') return null;
  return keychainNeedLine(report.value.id === here ? null : name);
}
