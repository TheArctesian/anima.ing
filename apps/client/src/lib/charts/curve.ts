/** How a line goes from one point to the next: straight, or a smooth curve through each point. */
export type ChartCurve = 'straight' | 'smooth';

type Pair = readonly [number, number];

function pairsOf(points: string): Pair[] {
  return points
    .split(' ')
    .filter((each) => each !== '')
    .map((each) => {
      const [x = 0, y = 0] = each.split(',').map(Number);
      return [x, y] as const;
    });
}

function format(value: number): string {
  return String(Math.round(value * 100) / 100);
}

function secant(from: Pair, to: Pair): number {
  const run = to[0] - from[0];
  return run === 0 ? 0 : (to[1] - from[1]) / run;
}

/**
 * The slope at each point for a monotone curve (Fritsch and Carlson): a turn in the values is flat, so the curve never
 * goes past a value or under the baseline between two days.
 */
function slopes(pairs: readonly Pair[]): number[] {
  const secants = pairs.slice(1).map((pair, index) => secant(pairs[index] ?? pair, pair));
  return pairs.map((pair, index) => {
    const before = secants[index - 1];
    const after = secants[index];
    if (before === undefined || after === undefined) return before ?? after ?? 0;
    if (before * after <= 0) return 0;
    const left = pair[0] - (pairs[index - 1]?.[0] ?? pair[0]);
    const right = (pairs[index + 1]?.[0] ?? pair[0]) - pair[0];
    const weighted = (before * right + after * left) / (left + right);
    return Math.sign(before) * Math.min(Math.abs(before), Math.abs(after), Math.abs(weighted) / 2) * 2;
  });
}

/** The cubic segments from the first pair through the rest, without the move to the first pair. */
function segments(pairs: readonly Pair[]): string {
  const slope = slopes(pairs);
  return pairs
    .slice(1)
    .map((to, index) => {
      const from = pairs[index] ?? to;
      const third = (to[0] - from[0]) / 3;
      const first = `${format(from[0] + third)},${format(from[1] + (slope[index] ?? 0) * third)}`;
      const second = `${format(to[0] - third)},${format(to[1] - (slope[index + 1] ?? 0) * third)}`;
      return ` C${first} ${second} ${format(to[0])},${format(to[1])}`;
    })
    .join('');
}

function start(pair: Pair | undefined): string {
  return pair === undefined ? '' : `${format(pair[0])},${format(pair[1])}`;
}

/** The SVG path of a line through `points` ("x,y x,y …", as a polyline takes them). */
export function linePath(points: string): string {
  const pairs = pairsOf(points);
  return pairs.length === 0 ? '' : `M${start(pairs[0])}${segments(pairs)}`;
}

/** The SVG path of a band whose `points` are its upper edge, then its lower edge from the right, in equal halves. */
export function bandPath(points: string): string {
  const pairs = pairsOf(points);
  const upper = pairs.slice(0, pairs.length / 2);
  const lower = pairs.slice(pairs.length / 2);
  if (upper.length === 0) return '';
  return `M${start(upper[0])}${segments(upper)} L${start(lower[0])}${segments(lower)} Z`;
}
