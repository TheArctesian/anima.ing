import type { CheckDefaults } from '$lib/checks/defaults/api';
import type { CheckDefaultsInput } from '$lib/hub/generated/graphql';
import { LIMITS, toNumber } from '../form/model/range';
import type { CheckSettingsText } from '../form/model/validate';
import { defaultsText } from '../form/model/values';

/** The four settings of D-26, in form order: what each does in plain words, and the unit beside its field. */
export const SETTING_FIELDS = [
  { key: 'intervalSeconds', label: 'Check every', unit: 'seconds', about: 'How often a new check runs.', bounds: LIMITS.intervalSeconds },
  { key: 'retries', label: 'Tries before Down', unit: 'tries', about: 'Failures in a row before the device shows Down.', bounds: LIMITS.retries },
  { key: 'retryIntervalSeconds', label: 'Wait between tries', unit: 'seconds', about: 'After a failure, how long until the next try.', bounds: LIMITS.retryIntervalSeconds },
  { key: 'degradedThresholdMs', label: 'Slow above', unit: 'ms', about: 'A slower answer marks the check Degraded.', bounds: LIMITS.degradedThresholdMs },
] as const satisfies readonly { key: keyof CheckDefaults; label: string; unit: string; about: string; bounds: readonly [number, number] }[];

const STEPS = [['h', 3_600_000], ['min', 60_000], ['s', 1000], ['ms', 1]] as const;

/** A duration in the largest unit that divides it: 86400 seconds is "24 h", 600000 ms is "10 min". */
function duration(milliseconds: number): string {
  const [name, size] = STEPS.find(([, each]) => milliseconds % each === 0) ?? STEPS[3];
  return `${String(milliseconds / size)} ${name}`;
}

/** The allowed range of a setting in words a person reads at once ("10 s to 24 h"). */
export function rangeText(unit: string, [min, max]: readonly [number, number]): string {
  if (unit === 'seconds') return `${duration(min * 1000)} to ${duration(max * 1000)}`;
  if (unit === 'ms') return `${duration(min)} to ${duration(max)}`;
  return `${String(min)} to ${String(max)}`;
}

/** The values to send for settings that passed `settingsErrors`. */
export function defaultsInput(text: CheckSettingsText): CheckDefaultsInput {
  return {
    intervalSeconds: toNumber(text.intervalSeconds),
    retries: toNumber(text.retries),
    retryIntervalSeconds: toNumber(text.retryIntervalSeconds),
    degradedThresholdMs: toNumber(text.degradedThresholdMs),
  };
}

export type SettingKey = (typeof SETTING_FIELDS)[number]['key'];

/** D-26: defaults fill only the settings the operator has not touched. */
export function untouchedSettings(touched: ReadonlySet<SettingKey>, defaults: CheckDefaults): Partial<CheckSettingsText> {
  const wanted = defaultsText(defaults);
  const patch: Partial<CheckSettingsText> = {};
  for (const { key } of SETTING_FIELDS) if (!touched.has(key)) patch[key] = wanted[key];
  return patch;
}
