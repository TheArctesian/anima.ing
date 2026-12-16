/** A reading as text; `null` (no value yet) is a dash, never 0 (MET-007). */
export type UnitFormatter = (value: number | null) => string;

/** MET-004: a metric strictly above this is degraded. */
export const DEGRADED_ABOVE = 85;

const UNKNOWN = '—';
const IEC = ['B', 'KiB', 'MiB', 'GiB', 'TiB', 'PiB'] as const;

function known(value: number | null): value is number {
  return value !== null && Number.isFinite(value);
}

/** Foreground Android process samples often use less than one percent of capacity. */
export const formatAppCpu: UnitFormatter = (value) => (known(value) ? `${String(Math.round(value * 100) / 100)} %` : UNKNOWN);

/** The style of the device card (MET-004). */
export const formatPercent: UnitFormatter = (value) => (known(value) ? `${String(Math.round(value))} %` : UNKNOWN);

export const formatBytes: UnitFormatter = (value) => {
  if (!known(value)) return UNKNOWN;
  let scaled = Math.abs(value);
  let step = 0;
  while (scaled >= 1024 && step < IEC.length - 1) {
    scaled /= 1024;
    step += 1;
  }
  const sign = value < 0 ? '-' : '';
  const digits = step === 0 ? String(Math.round(scaled)) : scaled.toFixed(1);
  return `${sign}${digits} ${IEC[step]}`;
};

export const formatBytesPerSecond: UnitFormatter = (value) => (known(value) ? `${formatBytes(value)}/s` : UNKNOWN);

export const formatLoad: UnitFormatter = (value) => (known(value) ? value.toFixed(2) : UNKNOWN);

/** A projected decode range. Keep sub-token rates distinct from a stopped worker. */
export function formatSpeed(speed: { low: number; high: number; basis: string } | null | undefined): string {
  if (speed == null || !Number.isFinite(speed.low) || !Number.isFinite(speed.high) || speed.low <= 0 || speed.low > speed.high) return '';
  const rate = (value: number): string => value < 0.01 ? '<0.01' : value.toFixed(value < 1 ? 2 : value < 10 ? 1 : 0);
  const low = rate(speed.low);
  const high = rate(speed.high);
  const label = speed.basis.startsWith('Reference GPU') ? 'Ref. GPU est.' : 'Est.';
  return `${label} ${low === high ? low : `${low}–${high}`} tok/s`;
}
