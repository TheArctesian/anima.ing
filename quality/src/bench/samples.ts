// Summary of the samples of one metric: median, spread and p95 (pure).

export interface Summary {
  n: number;
  median: number;
  min: number;
  max: number;
  p95: number;
  /** (max - min) / median, so that runs of different size compare. */
  spread: number;
}

function quantile(sorted: number[], q: number): number {
  if (sorted.length === 0) return Number.NaN;
  const at = (sorted.length - 1) * q;
  const low = Math.floor(at);
  const high = Math.ceil(at);
  const lowValue = sorted[low] ?? Number.NaN;
  const highValue = sorted[high] ?? Number.NaN;
  return lowValue + (highValue - lowValue) * (at - low);
}

export function summarise(samples: number[]): Summary {
  const sorted = [...samples].sort((a, b) => a - b);
  const median = quantile(sorted, 0.5);
  const min = sorted[0] ?? Number.NaN;
  const max = sorted.at(-1) ?? Number.NaN;
  return { n: sorted.length, median, min, max, p95: quantile(sorted, 0.95), spread: median === 0 ? 0 : (max - min) / median };
}
