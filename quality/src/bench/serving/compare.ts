// Pair by synthetic scenario and session, never by the order of incoming files.
import { summarise } from "../samples.ts";
import type { Result } from "./stream.ts";

export interface Range { low: number; high: number }
export interface Batch {
  version: 1;
  arm: string;
  session: number;
  model: string;
  clients: number;
  tokens: number;
  cold: boolean;
  range: Range | null;
  disk: { limitBytes: number | null; swapMaxBytes: number | null; drive: string } | null;
  rows: Result[];
}

export function accuracy(range: Range, rates: number[]) {
  const middle = (range.low + range.high) / 2;
  const errors = rates.map((n) => Math.abs(n - middle) / n * 100);
  return {
    n: rates.length, mapePct: errors.reduce((sum, n) => sum + n, 0) / rates.length,
    medianAbsolutePct: summarise(errors).median, intervalWidth: range.high - range.low,
    coveragePct: rates.filter((n) => n >= range.low && n <= range.high).length * 100 / rates.length,
  };
}

function measurements(rows: Result[]) {
  const values = rows.map((row) => row.tokensPerSecond);
  const reads = rows.flatMap((r) => r.reads ? [r.reads] : []);
  return {
    tokensPerSecond: summarise(values),
    firstMs: summarise(rows.map((r) => r.firstMs)),
    totalMs: summarise(rows.map((r) => r.totalMs)),
    decodeReadBytes: reads.length ? summarise(reads.map((r) => r.decodeBytes)) : null,
    lateReadBytes: reads.length ? summarise(reads.map((r) => r.lateBytes)) : null,
    peakSampledBytes: reads.length ? Math.max(...reads.map((r) => r.peakSampledBytes)) : null,
    sustainedReads: rows.filter((r) => r.reads?.sustained).length,
    nativeTimings: rows.filter((r) => r.timing === "native").length,
    cachedUnknown: rows.filter((r) => r.cached === null).length,
  };
}

function totals(rows: Result[], clients: number) {
  let sum = 0;
  for (let i = 0; i < rows.length; i += clients) {
    sum += Math.max(...rows.slice(i, i + clients).map((row) => row.totalMs));
  }
  return sum;
}

function spill(batches: Batch[], warm: Result[]) {
  return batches.every((batch) => batch.clients === 1 && batch.disk?.swapMaxBytes === 0
    && Number.isSafeInteger(batch.disk.limitBytes) && (batch.disk.limitBytes ?? 0) > 0)
    && warm.every((r) => r.reads?.sustained);
}

function byPrompt(warm: Result[], parity: number) {
  const rows = warm.filter((r) => r.index % 2 === parity);
  return rows.length ? measurements(rows) : null;
}

function arm(batches: Batch[]) {
  const reference = batches[0];
  const first = reference.rows[0];
  const sessions = new Set<number>();
  const warm: Result[] = [];
  const cold: number[] = [];
  let warmMs = 0;
  for (const batch of batches) {
    validateBatch(batch, reference);
    if (batch.arm !== reference.arm || batch.model !== reference.model || batch.tokens !== reference.tokens
      || batch.clients !== reference.clients || sessions.has(batch.session)) throw new Error("Repeated session or mixed arms");
    if (JSON.stringify(batch.range) !== JSON.stringify(reference.range)) throw new Error("Keep the pre-run estimate fixed");
    sessions.add(batch.session);
    const rows = batch.rows.slice(batch.clients);
    if (batch.cold) cold.push(totals(batch.rows.slice(0, batch.clients), batch.clients));
    warmMs += totals(rows, batch.clients);
    warm.push(...rows);
  }
  const summary = measurements(warm);
  const range = reference.range;
  return {
    arm: reference.arm, engine: first.engine, peerLayers: first.peerLayers, coldMs: cold,
    short: byPrompt(warm, 1), long: byPrompt(warm, 0),
    spillConfirmed: spill(batches, warm),
    warm: summary, warmMs, sessionMs: warmMs + cold.reduce((sum, n) => sum + n, 0),
    heldOut: range ? accuracy(range, warm.map((r) => r.tokensPerSecond)) : null,
  };
}

function validateBatch(batch: Batch, reference: Batch) {
  if (batch.version !== 1 || batch.rows.length < 2 * batch.clients || ![1, 2].includes(batch.clients)
    || batch.rows.length % batch.clients || !Number.isInteger(batch.session)) throw new Error("Invalid batch");
  const first = reference.rows[0];
  for (const [index, row] of batch.rows.entries()) {
    if (row.index !== index || row.output !== batch.tokens || row.copy !== first.copy || row.node !== first.node
      || row.engine !== first.engine || row.peerLayers !== first.peerLayers) throw new Error("Route or workload changed");
    if (![row.firstMs, row.totalMs, row.tokensPerSecond].every((n) => Number.isFinite(n) && n > 0)) {
      throw new Error("Invalid timing");
    }
  }
}

function signature(batch: Batch) {
  const { model, tokens, clients, cold, disk, session, rows } = batch;
  const { copy, node } = rows[0];
  return JSON.stringify({ model, tokens, clients, cold, disk, session, copy, node, size: rows.length });
}

export function compare(left: Batch[], right: Batch[]) {
  if (!left.length || left.length !== right.length) throw new Error("Need matched sessions");
  const sort = (xs: Batch[]) => xs.toSorted((a, b) => a.session - b.session);
  const a = sort(left);
  const b = sort(right);
  for (const [i, batch] of a.entries()) {
    if (signature(batch) !== signature(b[i])) throw new Error("Unmatched model, workload or limits");
  }
  const base = arm(a);
  const other = arm(b);
  const rowsA = a.flatMap((r) => r.rows.slice(r.clients));
  const rowsB = b.flatMap((r) => r.rows.slice(r.clients));
  const delta = rowsA.map((r, i) => rowsB[i].totalMs - r.totalMs);
  const all = [...rowsA, ...rowsB];
  const placementsKnown = all.every((r) => Number.isInteger(r.peerLayers) && (r.peerLayers ?? -1) >= 0);
  return {
    base, other, pairedDifferenceMs: summarise(delta),
    warmReductionPct: (1 - other.warmMs / base.warmMs) * 100,
    coldSessionReductionPct: a.every((batch) => batch.cold) ? (1 - other.sessionMs / base.sessionMs) * 100 : null,
    firstTokenWithinTenPct: other.warm.firstMs.p95 <= base.warm.firstMs.p95 * 1.1,
    sampleMinimum: rowsA.length >= 20 && base.coldMs.length >= 3,
    placementsKnown,
    distinctPlacement: base.engine !== other.engine || (placementsKnown && base.peerLayers !== other.peerLayers),
    matchedInputTokens: rowsA.every((r, i) => r.input !== null && r.input === rowsB[i].input),
    zeroCached: all.every((r) => r.cached === 0),
    spillConfirmed: base.spillConfirmed && other.spillConfirmed,
  };
}
