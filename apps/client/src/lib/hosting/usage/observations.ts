// HSE-024: a total describes every member in one exact device capture.

import type { ContainerUsage } from '$lib/containers/api';
import type { ContainerRow } from '$lib/containers/rows';

interface Measure {
  readonly observed: number;
  readonly value: number | null;
}

interface Usage {
  readonly members: number;
  readonly at: string | null;
  readonly mixed: boolean;
  readonly cpu: Measure;
  readonly memory: Measure;
  readonly memoryLimit: number | null;
}

const observed = (value: number | null): value is number => value !== null && Number.isFinite(value) && value >= 0;
const exactBytes = (value: number | null): value is number => observed(value) && Number.isSafeInteger(value);

function measure(values: readonly number[], total: number, sameCapture: boolean): Measure {
  const sum = values.reduce((accumulated, value) => accumulated + value, 0);
  return { observed: values.length, value: total > 0 && sameCapture && values.length === total && Number.isFinite(sum) ? sum : null };
}

export function usageOf(members: readonly Pick<ContainerRow, 'usage'>[]): Usage {
  const samples = members.map((row) => row.usage).filter((value): value is ContainerUsage =>
    value != null && Number.isFinite(Date.parse(value.at)));
  const captures = new Set(samples.map((sample) => sample.at));
  const sameCapture = captures.size === 1;
  const memory = measure(samples.map((sample) => sample.memoryBytes).filter(exactBytes), members.length, sameCapture);
  const limit = members.length === 1 ? samples[0]?.memoryLimitBytes ?? null : null;
  return {
    members: members.length,
    at: sameCapture ? samples[0]?.at ?? null : null,
    mixed: captures.size > 1,
    cpu: measure(samples.map((sample) => sample.cpuPercent).filter(observed), members.length, sameCapture),
    memory: { ...memory, value: exactBytes(memory.value) ? memory.value : null },
    memoryLimit: exactBytes(limit) && limit > 0 ? limit : null,
  };
}

const percent = new Intl.NumberFormat(undefined, { maximumFractionDigits: 2 });
export const cpuText = (value: number): string => value > 0 && value < 0.01 ? '<0.01 %' : `${percent.format(value)} %`;
