import type { SeriesColour } from '$lib/charts/plot';

export const CHART_FENCE = 'anima-chart-v1';
const MAX_DESCRIPTOR = 24_000;
const MAX_LABEL = 120;
const MAX_CATEGORIES = 24;
const MAX_SERIES = 6;
const COLOURS: readonly SeriesColour[] = [1, 2, 3, 4, 5, 6];

interface Series {
  readonly label: string;
  readonly colour: SeriesColour;
  readonly values: readonly (number | null)[];
}

export interface ReplyChart {
  readonly title: string;
  readonly unit: string;
  readonly categories: readonly string[];
  readonly series: readonly Series[];
  readonly fallback: string;
}

export type ParsedChart =
  | { readonly kind: 'chart'; readonly chart: ReplyChart }
  | { readonly kind: 'unavailable'; readonly fallback: string };

export interface ChartPoint {
  readonly series: string;
  readonly category: string;
  readonly value: number;
}

export interface ChartSelection {
  readonly title: string;
  readonly unit: string;
  readonly points: readonly ChartPoint[];
}

function record(value: unknown, keys: readonly string[]): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
    && Object.keys(value).length === keys.length && keys.every((key) => Object.hasOwn(value, key));
}

function label(value: unknown): value is string {
  return typeof value === 'string' && value.trim() !== '' && value.length <= MAX_LABEL;
}

function strings(value: unknown): value is readonly string[] {
  return Array.isArray(value) && value.length > 0 && value.length <= MAX_CATEGORIES && value.every(label)
    && new Set(value).size === value.length;
}

function data(value: unknown): value is number | null {
  return value === null || (typeof value === 'number' && Number.isFinite(value) && Math.abs(value) <= 1e15);
}

function seriesOf(value: unknown, width: number): Series[] | null {
  if (!Array.isArray(value) || value.length === 0 || value.length > MAX_SERIES) return null;
  const labels = new Set<string>();
  const result: Series[] = [];
  for (const [index, item] of value.entries()) {
    const colour = COLOURS[index];
    if (colour === undefined || !record(item, ['label', 'values']) || !label(item.label) || labels.has(item.label)
      || !Array.isArray(item.values) || item.values.length !== width || !item.values.every(data)) return null;
    labels.add(item.label);
    result.push({ label: item.label, colour, values: item.values });
  }
  return result;
}

export function chart(text: string, complete: boolean): ParsedChart {
  const unavailable = (fallback = ''): ParsedChart => ({ kind: 'unavailable', fallback });
  if (!complete || text.length > MAX_DESCRIPTOR) return unavailable();
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    return unavailable();
  }
  if (!record(value, ['title', 'unit', 'categories', 'series', 'fallback'])
    || typeof value.fallback !== 'string' || value.fallback.trim() === '' || value.fallback.length > 1_024) return unavailable();
  const { title, unit, categories, fallback } = value;
  if (!label(title) || typeof unit !== 'string' || unit.length > 32 || !strings(categories)) return unavailable(fallback);
  const series = seriesOf(value.series, categories.length);
  if (series === null || !series.some((one) => one.values.some((point) => point !== null))) return unavailable(fallback);
  return { kind: 'chart', chart: { title, unit, categories, series, fallback } };
}

export function plotDomain(series: readonly Series[]): { low: number; high: number } {
  const values = series.flatMap((one) => one.values.map((value) => value ?? 0));
  const low = Math.min(0, ...values);
  const high = Math.max(0, ...values);
  return { low, high: high === low ? 1 : high };
}

export function valuePosition(value: number, domain: { low: number; high: number }): number {
  return (100 * (domain.high - value)) / (domain.high - domain.low);
}
