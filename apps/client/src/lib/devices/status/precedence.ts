import { statusLabel, type DeviceStatus } from '../card/card';

/** The one status a device shows (DEV-006): the hub's five, and Expected offline and Warning, which only the precedence below produces. */
export type CombinedStatus = DeviceStatus | 'WARNING' | 'EXPECTED_OFFLINE';

export interface CheckState {
  readonly name: string;
  readonly status: DeviceStatus;
  readonly paused: boolean;
}

export type SecurityWarning = 'HOST_KEY_CHANGED' | 'CERTIFICATE_CHANGED';

export interface Expiry {
  readonly kind: 'CERTIFICATE' | 'DOMAIN';
  readonly name: string;
  readonly daysLeft: number;
}

export interface StatusFacts {
  /** The device is inside a maintenance window, or its manual flag is set. */
  readonly maintenance: boolean;
  /** The deadline of the device's restart notice while it is ahead (`restartDeadline`, AOS-046); null otherwise. */
  readonly expectedOfflineUntil: string | null;
  readonly checks: readonly CheckState[];
  readonly securityWarnings: readonly SecurityWarning[];
  readonly expiries: readonly Expiry[];
  /** The shortest NOT-006 threshold in days (default 7): an expiry fewer days away is a warning. */
  readonly warnWithinDays: number;
  readonly metricsOverThreshold: readonly string[];
}

export interface StatusReason {
  readonly status: CombinedStatus;
  readonly text: string;
}

export interface CombinedResult {
  readonly status: CombinedStatus;
  readonly reasons: readonly StatusReason[];
}

const WARNING_TEXT: Record<SecurityWarning, string> = {
  HOST_KEY_CHANGED: 'SSH host key changed',
  CERTIFICATE_CHANGED: 'Certificate changed',
};

function enabled(facts: StatusFacts): readonly CheckState[] {
  return facts.checks.filter((check) => !check.paused);
}

function reasons(status: CombinedStatus, texts: readonly string[]): StatusReason[] {
  return texts.map((text) => ({ status, text }));
}

function days(count: number): string {
  if (count < 0) return 'has expired';
  return count === 1 ? 'expires in 1 day' : `expires in ${String(count)} days`;
}

function maintenanceReasons(facts: StatusFacts): StatusReason[] {
  return reasons('MAINTENANCE', facts.maintenance ? ['In a maintenance window'] : []);
}

function expectedOfflineReasons(facts: StatusFacts): StatusReason[] {
  return reasons('EXPECTED_OFFLINE', facts.expectedOfflineUntil === null ? [] : [restartReason(facts.expectedOfflineUntil)]);
}

function downReasons(facts: StatusFacts): StatusReason[] {
  return reasons('DOWN', enabled(facts).filter((check) => check.status === 'DOWN').map((check) => `${check.name} is down`));
}

function warningReasons(facts: StatusFacts): StatusReason[] {
  const soon = facts.expiries.filter((expiry) => expiry.daysLeft < facts.warnWithinDays);
  const label = (expiry: Expiry): string => `${expiry.kind === 'CERTIFICATE' ? 'Certificate' : 'Domain'} ${expiry.name} ${days(expiry.daysLeft)}`;
  return reasons('WARNING', [...facts.securityWarnings.map((warning) => WARNING_TEXT[warning]), ...soon.map(label)]);
}

function degradedReasons(facts: StatusFacts): StatusReason[] {
  const slow = enabled(facts).filter((check) => check.status === 'DEGRADED').map((check) => `${check.name} is degraded`);
  return reasons('DEGRADED', [...slow, ...facts.metricsOverThreshold.map((metric) => `${metric} over threshold`)]);
}

function restingReason(facts: StatusFacts): StatusReason {
  const checks = enabled(facts);
  if (checks.some((check) => check.status === 'UP')) return { status: 'UP', text: 'At least one check is up' };
  const text = checks.length === 0 && facts.checks.length > 0 ? 'All checks paused' : 'No results yet';
  return { status: 'UNKNOWN', text };
}

/** DEV-006: Maintenance, Expected offline, Down, Warning, Degraded, Up, Unknown; the first that applies wins. */
export function combinedStatus(facts: StatusFacts): CombinedResult {
  const rules = [maintenanceReasons, expectedOfflineReasons, downReasons, warningReasons, degradedReasons];
  const applied = rules.flatMap((rule) => rule(facts));
  const [first] = applied;
  if (first === undefined) {
    const resting = restingReason(facts);
    return { status: resting.status, reasons: [resting] };
  }
  return { status: first.status, reasons: applied };
}

/** The hub's `expectedOfflineUntil` while it is after `now` (MW-005, NOT-010); null otherwise, so a passed deadline shows the device as it is. */
export function restartDeadline(device: { readonly expectedOfflineUntil?: string | null }, now: number): string | null {
  const until = device.expectedOfflineUntil;
  return until != null && Date.parse(until) > now ? until : null;
}

/** The status a device shows (DEV-006): Maintenance first, then Expected offline (R-905) before the hub's status. */
export function shownStatus(device: { readonly status: DeviceStatus; readonly expectedOfflineUntil?: string | null }, now: number): CombinedStatus {
  if (device.status === 'MAINTENANCE') return device.status;
  return restartDeadline(device, now) === null ? device.status : 'EXPECTED_OFFLINE';
}

/** The reason of Expected offline with its time (MW-005). */
export function restartReason(until: string): string {
  return `Restarting, expected back by ${new Date(until).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}`;
}

/** The word of a shown status, never colour alone (UI-003). */
export function shownLabel(status: CombinedStatus): string {
  if (status === 'WARNING') return 'Warning';
  return status === 'EXPECTED_OFFLINE' ? 'Expected offline' : statusLabel(status);
}

/** The `data-edge` of a list row: none when Up; Expected offline has the calm edge of Maintenance, as its badge has. */
export function edgeOf(status: CombinedStatus): string | undefined {
  if (status === 'UP') return undefined;
  return status === 'EXPECTED_OFFLINE' ? 'maintenance' : status.toLowerCase();
}
