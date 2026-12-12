import type { DeviceThresholdAlert, DeviceThresholdReceipt } from './api';

const percent = new Intl.NumberFormat(undefined, {
  style: 'percent', minimumFractionDigits: 0, maximumFractionDigits: 2,
});
const date = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'medium' });

type Evidence = DeviceThresholdAlert['evidence']['state'];
type Operation = DeviceThresholdReceipt['operation'];

const EVIDENCE: Readonly<Record<Evidence, string>> = {
  ABOVE: 'Above threshold',
  BELOW: 'Below threshold',
  MIXED: 'Mixed evidence',
  STALE: 'Stale evidence',
  UNKNOWN: 'Incomplete evidence',
};

const OPERATIONS: Readonly<Record<Operation, string>> = {
  CREATE: 'Create threshold rule',
  UPDATE: 'Update threshold rule',
  MUTE: 'Mute delivery',
  CLEAR_MUTE: 'Clear the mute',
};

export function evidenceLabel(state: Evidence): string {
  return EVIDENCE[state];
}

export function operationLabel(operation: Operation): string {
  return OPERATIONS[operation];
}

export function formatBasisPoints(value: number | null | undefined): string {
  return value === null || value === undefined ? '—' : percent.format(value / 10_000);
}

export function formatMinuteMean(value: number | null): string {
  return value === null ? '—' : percent.format(value / 100);
}

export function formatMoment(value: string | null | undefined): string {
  const timestamp = value === null || value === undefined ? Number.NaN : Date.parse(value);
  return Number.isFinite(timestamp) ? date.format(timestamp) : '—';
}

export function exactUuid(value: string): boolean {
  return value !== '00000000-0000-0000-0000-000000000000'
    && /^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/u.test(value);
}
