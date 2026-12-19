// K7 verdicts on the hub's Prometheus text (INT-001, INT-002, D-24); a reason never quotes the text, whose labels are the operator's names.
import type { Family } from "./prometheus-text.ts";

const CHECK_LABELS = ["check_id", "check_name", "check_type", "device_id", "device_name", "site"] as const;
const DEVICE_LABELS = ["device_id", "device_name", "site"] as const;

export const K7_FAMILIES: Readonly<Record<string, readonly string[]>> = {
  anima_check_status: CHECK_LABELS,
  anima_check_up: CHECK_LABELS,
  anima_check_response_time_seconds: CHECK_LABELS,
  anima_check_uptime_ratio: [...CHECK_LABELS, "window"],
  anima_check_certificate_days_left: CHECK_LABELS,
  anima_check_domain_days_left: CHECK_LABELS,
  anima_device_status: DEVICE_LABELS,
  anima_link_device_path: DEVICE_LABELS,
  anima_link_device_sent_bytes_total: DEVICE_LABELS,
  anima_link_device_received_bytes_total: DEVICE_LABELS,
};

/** The K7 families that are counters: the byte totals of the link (LNK-019). Each other K7 family is a gauge. */
export const K7_COUNTERS: ReadonlySet<string> = new Set(["anima_link_device_sent_bytes_total", "anima_link_device_received_bytes_total"]);

/** The `window` values of `anima_check_uptime_ratio` (CHK-011). */
export const WINDOWS: readonly string[] = ["1d", "7d", "30d"];

const K7_LABEL_NAMES: Readonly<Record<string, true>> = Object.fromEntries(
  [...CHECK_LABELS, "window"].map((label) => [label, true]),
);

const ID_LABELS = new Set(["check_id", "device_id", "site"]);
const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;

// A heuristic; the exact D-24 label names are the hard rule (S-C7).
const VOLATILE: readonly RegExp[] = [
  /\d{4}-\d{2}-\d{2}/,
  /\d{1,2}:\d{2}(?::\d{2})?/,
  /^[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?$/,
  /^\d+(?:\.\d+)?(?:ns|us|µs|ms|s|m|h|d|w|y)$/,
  /^\d{1,3}(?:\.\d{1,3}){3}(?:\/\d{1,2})?(?::\d+)?$/,
  /^\[?[0-9a-fA-F]*:[0-9a-fA-F]*:[0-9a-fA-F:.]*\]?(?:\/\d{1,3})?$/,
  /^\[?[A-Za-z0-9.:-]+\]?:\d{1,5}$/,
  /^(?:up|down|degraded|maintenance|unknown|paused)$/i,
];

export function familiesVerdict(families: ReadonlyMap<string, Family>): string | undefined {
  for (const name of Object.keys(K7_FAMILIES)) {
    const family = families.get(name);
    if (family === undefined) {
      return `the family ${name} is missing`;
    }
    const type = K7_COUNTERS.has(name) ? "counter" : "gauge";
    if (family.type !== type) {
      return `the family ${name} is not a ${type}`;
    }
  }
  const extra = [...families.keys()].some((name) => !(name in K7_FAMILIES));
  return extra ? "the text has a family K7 does not list" : undefined;
}

export function labelsVerdict(families: ReadonlyMap<string, Family>): string | undefined {
  for (const [name, expected] of Object.entries(K7_FAMILIES)) {
    for (const sample of families.get(name)?.samples ?? []) {
      const names = sample.labels.map(([label]) => label);
      if (names.length !== expected.length || !expected.every((label) => names.includes(label))) {
        return `a sample of ${name} has other labels than D-24 states`;
      }
      const window = sample.labels.find(([label]) => label === "window")?.[1];
      if (window !== undefined && !WINDOWS.includes(window)) {
        return "a window label is not 1d, 7d or 30d";
      }
    }
  }
  return undefined;
}

export function steadyLabel(label: string, value: string): boolean {
  if (ID_LABELS.has(label)) {
    return UUID.test(value);
  }
  return label === "window" ? WINDOWS.includes(value) : !VOLATILE.some((shape) => shape.test(value));
}

export function labelValuesVerdict(families: ReadonlyMap<string, Family>): string | undefined {
  for (const family of families.values()) {
    for (const sample of family.samples) {
      const unsteady = sample.labels.find(([label, value]) => !steadyLabel(label, value));
      if (unsteady !== undefined) {
        const label = unsteady[0] in K7_LABEL_NAMES ? unsteady[0] : "label";
        return `a ${label} value is not steady: an ID that is not a UUID, or a time, number, address or status`;
      }
    }
  }
  return undefined;
}
