import type { Machine, Rollout } from '../api';
import { compareVersions, plural } from '../words';

/** What one press of "Update machines" starts: the release and the machines that take it (ROL-022, ROL-023). */
export interface Offer {
  readonly version: string;
  readonly takers: readonly Machine[];
}

/**
 * The machine of the hub is a device of kind `hub`, read as the hub reads it (spaces and case ignored); it goes in the last step
 * and cannot be first (ROL-025, R-908 item 2).
 */
export const isHubComputer = (machine: Machine): boolean => machine.kind.trim().toLowerCase() === 'hub';

/** The hub tells a stale machine nothing it can use, so the metrics decide (MET-018). */
export const isConnected = (machine: Machine): boolean => machine.metricsSource === 'DAEMON' && !machine.metricsStale;

/**
 * The highest release that a machine shows as "Update available", with the machines that show that release (ROL-006).
 * Null while a rollout is open, or when no machine can take a release.
 */
export function offerFor(machines: readonly Machine[], rollout: Rollout | null): Offer | null {
  if (rollout !== null) return null;
  const waiting = machines.filter((machine) => machine.update?.state === 'AVAILABLE' && machine.update.available != null);
  const version = waiting.map((machine) => machine.update?.available ?? '').reduce((best, each) => (compareVersions(each, best) > 0 ? each : best), '');
  if (version === '') return null;
  return { version, takers: waiting.filter((machine) => machine.update?.available === version) };
}

/** The machines that can be the first one: connected, and not the computer of the hub (ROL-025). */
export const firstChoices = (offer: Offer): readonly Machine[] => offer.takers.filter((machine) => isConnected(machine) && !isHubComputer(machine));

export const notConnected = (offer: Offer): readonly Machine[] => offer.takers.filter((machine) => !isConnected(machine));

/** "2 machines are not connected. They update when they connect." (ROL-039, ROL-040); no line when all are connected. */
export function notConnectedLine(count: number): string | null {
  if (count === 0) return null;
  return count === 1 ? '1 machine is not connected. It updates when it connects.' : `${String(count)} machines are not connected. They update when they connect.`;
}

export const takeLine = (offer: Offer): string => `${plural(offer.takers.length, 'machine takes', 'machines take')} Anima ${offer.version}.`;

export const STEPS_LINE = 'The other machines follow in steps of at most a quarter of the machines, 10 minutes apart.';

/** The default of the choice: the hub picks the first machine by ROL-025. */
export const BY_THE_HUB = 'Chosen by the hub';
