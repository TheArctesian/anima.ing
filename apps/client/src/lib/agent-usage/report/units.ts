// The units of `anima agents usage` (crates/anima-cli/src/agents/report.rs), with one difference: the page groups the
// thousands of a count and of a cost ("21,377", "25,661.88"), so a long number reads at a glance (AU-12).

const WHOLE = new Intl.NumberFormat('en-US', { maximumFractionDigits: 0 });
const CENTS = new Intl.NumberFormat('en-US', { minimumFractionDigits: 2, maximumFractionDigits: 2 });

export function whole(count: number): string {
  return WHOLE.format(count);
}

export function tokens(count: number): string {
  for (const [size, unit] of [
    [1e9, 'B'],
    [1e6, 'M'],
    [1e3, 'k'],
  ] as const) {
    if (count >= size) return `${(count / size).toFixed(1)}${unit}`;
  }
  return whole(count);
}

export function dollars(usd: number): string {
  return usd > 0 && usd < 0.005 ? '<0.01' : CENTS.format(usd);
}

/** The words of a cost that has no price (AIS-021). */
export const NO_PRICE = 'No price';
