import type { ChartSeries, SeriesColour } from '$lib/charts/plot';
import type { TimeWindow } from '$lib/charts/scales';
import type { AgentSource } from '$lib/hub/generated/graphql';
import type { AgentUsageView, UsageSums } from '../api';
import type { Count } from '../query';
import { sourceName } from '../report/words';

const DAY_MS = 86_400_000;

export function totalTokens(sums: UsageSums): number {
  return sums.inputTokens + sums.outputTokens + sums.cacheReadTokens + sums.cacheWriteTokens;
}

export function countOf(sums: UsageSums, count: Count): number {
  if (count === 'tokens') return totalTokens(sums);
  return count === 'sessions' ? sums.sessions : (sums.estimatedCostUsd ?? 0);
}

export interface Picked {
  readonly source: AgentSource | null;
  readonly model: string | null;
}

/** One UTC day of the chart: its sum, and the part of each line in the order of the lines. */
export interface DayValue {
  /** `YYYY-MM-DD`, UTC. */
  readonly day: string;
  readonly at: number;
  readonly value: number | null;
  readonly parts: readonly (number | null)[];
}

export interface DayLines {
  readonly days: readonly DayValue[];
  /** One line for each program, or one for the picked program and model; each fills down to zero. */
  readonly series: readonly ChartSeries[];
  readonly span: TimeWindow;
}

/** A program keeps its colour whatever the filter, so a line is never painted again (dataviz: colour follows the entity). */
const PROGRAM_COLOURS: Readonly<Partial<Record<string, SeriesColour>>> = { CLAUDE_CODE: 1, CODEX: 5, GROK: 2 };
const OTHER_COLOUR: SeriesColour = 3;
const PROGRAM_ORDER = ['CLAUDE_CODE', 'CODEX', 'GROK'];

function utcDays(firstDay: string, lastDay: string): number[] {
  const first = Date.parse(`${firstDay}T00:00:00Z`);
  const last = Date.parse(`${lastDay}T00:00:00Z`);
  if (Number.isNaN(first) || Number.isNaN(last) || last < first) return [];
  const days: number[] = [];
  // A view is at most 366 days (the hub's limit); the bound keeps a wrong answer from a long loop.
  for (let at = first; at <= last && days.length < 400; at += DAY_MS) days.push(at);
  return days;
}

function programRank(source: string): number {
  const rank = PROGRAM_ORDER.indexOf(source);
  return rank === -1 ? PROGRAM_ORDER.length : rank;
}

// An absent day has no use. An active day without any priced models has an unknown cost.
function addCount(prior: number | null | undefined, value: number | null): number | null {
  return value === null ? prior ?? null : (prior ?? 0) + value;
}

/** The lines of the chart (AIS-020): one for each program with use in the view, or the picked program and model only. */
export function dayLines(view: Pick<AgentUsageView, 'firstDay' | 'lastDay' | 'days'>, count: Count, picked: Picked | null, pickedName = ''): DayLines {
  const days = utcDays(view.firstDay, view.lastDay);
  const sums = new Map<string, Map<string, number | null>>();
  const totals = new Map<string, number | null>();
  for (const row of view.days) {
    if (picked !== null && (row.source !== picked.source || row.model !== picked.model)) continue;
    const key = row.source ?? '';
    const line = sums.get(key) ?? new Map<string, number | null>();
    const value = count === 'cost' ? row.estimatedCostUsd : countOf(row, count);
    line.set(row.day, addCount(line.get(row.day), value));
    totals.set(row.day, addCount(totals.get(row.day), value));
    sums.set(key, line);
  }
  const keys = [...sums.keys()].toSorted((one, other) => programRank(one) - programRank(other) || one.localeCompare(other));
  const dayText = (at: number) => new Date(at).toISOString().slice(0, 10);
  const valueOf = (key: string, at: number) => {
    const value = sums.get(key)?.get(dayText(at));
    return value === undefined ? 0 : value;
  };
  const series = keys.map((key) => ({
    label: picked === null || pickedName === '' ? sourceName(key === '' ? null : (key as AgentSource)) : pickedName,
    colour: PROGRAM_COLOURS[key] ?? OTHER_COLOUR,
    points: days.map((at) => ({ at, value: valueOf(key, at), min: 0, max: valueOf(key, at) })),
  }));
  return {
    days: days.map((at) => {
      const parts = keys.map((key) => valueOf(key, at));
      const total = totals.get(dayText(at));
      return { day: dayText(at), at, value: total === undefined ? 0 : total, parts };
    }),
    series,
    span: { start: days[0] ?? 0, end: days.at(-1) ?? 0 },
  };
}

export interface ProgramTotal {
  readonly source: AgentSource | null;
  /** Null when no model in the program has a known price. */
  readonly value: number | null;
  readonly share: number | null;
}

/** Count only known estimates, keeping a real zero distinct from missing prices (AIS-021). */
export function programTotals(models: readonly (UsageSums & { readonly source: AgentSource | null })[], count: Count): ProgramTotal[] {
  const sums = new Map<AgentSource | null, number | null>();
  let all = 0;
  for (const row of models) {
    const value = count === 'cost' ? row.estimatedCostUsd : countOf(row, count);
    sums.set(row.source, addCount(sums.get(row.source), value));
    all += value ?? 0;
  }
  return [...sums]
    .map(([source, value]) => ({ source, value, share: value === null ? null : share(value, all) }))
    .toSorted((one, other) => (other.value ?? -1) - (one.value ?? -1));
}

export interface RepositoryLine {
  /** Null for the use that has no repository. */
  readonly repository: string | null;
  readonly sessions: number;
  readonly estimatedCostUsd: number | null;
  readonly lastDay: string | null;
}

/** Newest use first, then the larger estimate; the use with no repository last (AIS-020). */
export function repositoryLines(view: Pick<AgentUsageView, 'repositories' | 'newest'>): RepositoryLine[] {
  const newest = new Map<string | null, string>();
  for (const { repository, day } of view.newest) {
    const known = newest.get(repository);
    if (known === undefined || day > known) newest.set(repository, day);
  }
  const lines = view.repositories.map((row) => ({
    repository: row.repository,
    sessions: row.sessions,
    estimatedCostUsd: row.estimatedCostUsd,
    lastDay: newest.get(row.repository) ?? null,
  }));
  return lines.sort((one, other) => {
    if ((one.repository === null) !== (other.repository === null)) return one.repository === null ? 1 : -1;
    if (one.lastDay !== other.lastDay) return (other.lastDay ?? '') < (one.lastDay ?? '') ? -1 : 1;
    return (other.estimatedCostUsd ?? 0) - (one.estimatedCostUsd ?? 0);
  });
}

export function lastUseWords(lastDay: string | null, today: string): string {
  if (lastDay === null) return '';
  const days = Math.round((Date.parse(`${today}T00:00:00Z`) - Date.parse(`${lastDay}T00:00:00Z`)) / DAY_MS);
  if (Number.isNaN(days) || days < 0) return '';
  if (days === 0) return 'last use today';
  return days === 1 ? 'last use yesterday' : `last use ${String(days)} days ago`;
}

export function share(value: number, whole: number): number {
  return whole <= 0 ? 0 : Math.min(1, Math.max(0, value / whole));
}

export interface TokenPart {
  readonly label: 'Input' | 'Output' | 'Cache read' | 'Cache write';
  readonly tokens: number;
}

export function tokenParts(sums: UsageSums): TokenPart[] {
  return [
    { label: 'Input', tokens: sums.inputTokens },
    { label: 'Output', tokens: sums.outputTokens },
    { label: 'Cache read', tokens: sums.cacheReadTokens },
    { label: 'Cache write', tokens: sums.cacheWriteTokens },
  ];
}

export function shortDay(day: string): string {
  const at = new Date(`${day}T00:00:00Z`);
  if (Number.isNaN(at.getTime())) return day;
  return `${String(at.getUTCDate())} ${at.toLocaleString('en', { month: 'short', timeZone: 'UTC' })}`;
}

export function sharedHost(lines: readonly Pick<RepositoryLine, 'repository'>[]): string {
  const names = lines.flatMap((line) => (line.repository === null ? [] : [line.repository]));
  const first = names[0];
  const end = first?.indexOf('/') ?? -1;
  if (first === undefined || end <= 0) return '';
  const host = first.slice(0, end + 1);
  return names.every((name) => name.startsWith(host) && name.length > host.length) ? host : '';
}
