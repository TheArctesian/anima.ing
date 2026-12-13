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

export function savedSetupText(setup: SavedSetup | undefined): string {
  const problem = setupProblem(setup);
  if (problem !== null) return problem;
  return setup?.credentialStored === true && setup.acceptedHostKey === true
    ? 'SSH enabled with a stored credential and accepted host key'
    : 'Saved SSH setup details are unavailable';
}

export function dockerState(machine: Machine, tally: Tally | undefined): string {
  if (setupProblem(machine.setup) !== null || machine.state === 'DOWN') return 'Not checked';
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

/** H130. A stale report can still carry the old version. Only show K8 evidence at read time. */
export function versionText(report: HubResult<VersionReport> | null): string {
  if (report === null) return 'Reading version…';
  if (!report.ok) return `${refusalCode(report.error)} · Daemon version unavailable.`;
  const device = report.value;
  if (device === null) return 'NOT_FOUND · Machine unavailable.';
  if (device.metricsSource === 'SSH' || device.metricsSource === 'NONE') return 'NON_DAEMON_SOURCE · This machine does not report metrics through a daemon.';
  if (device.metricsSource !== 'DAEMON') return 'UNKNOWN_SOURCE · Unknown metrics source.';
  if (device.metricsStale !== false) return 'DAEMON_STALE · No fresh daemon report. Refresh after the next report.';
  if (device.daemonVersion === null) return 'No report';
  if (typeof device.daemonVersion !== 'string' || !/^[0-9][0-9A-Za-z.+-]{0,63}$/u.test(device.daemonVersion)) return 'INVALID_VERSION · Invalid daemon version.';
  return device.daemonVersion;
}
