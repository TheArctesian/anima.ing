/*
 * Copyright (c) 2025-present Mohamed Boudra
 * SPDX-License-Identifier: Apache-2.0
 * Adapted from Paseo at 6655aa7 for a bounded per-arrival streaming reveal in Anima.
 * See apps/client/static/LICENSE-Paseo.txt for the upstream license.
 */

const HORIZON_MS = 150;
const ARRIVAL_BATCH_MS = 50;
const FRAME_MS = 1000 / 60;
// Browser frame timestamps can be rounded. A small tolerance keeps the nominal clock at 60 Hz.
const FRAME_ROUNDING_MS = 0.75;
const segmenter = typeof Intl.Segmenter === 'function'
  ? new Intl.Segmenter(undefined, { granularity: 'grapheme' })
  : null;

interface Arrival {
  readonly at: number;
  length: number;
}

export function canPaceStream(): boolean {
  return segmenter !== null && typeof requestAnimationFrame === 'function';
}

/** Carries timing remainder forward so a higher refresh rate does not increase the reveal rate. */
export function nextStreamFrame(previous: number | null, now: number): number | null {
  if (previous === null) return now;
  const frames = Math.floor((now - previous + FRAME_ROUNDING_MS) / FRAME_MS);
  return frames < 1 ? null : previous + frames * FRAME_MS;
}

function dangling(text: string): number {
  const unit = text.charCodeAt(text.length - 1);
  if ((unit >= 0xd800 && unit <= 0xdbff) || unit === 0x200d) return 1;
  let end = text.length;
  while (end >= 2) {
    const point = text.codePointAt(end - 2);
    if (point === undefined || point < 0x1f1e6 || point > 0x1f1ff) break;
    end -= 2;
  }
  return (text.length - end) % 4;
}

function visibleCut(text: string, available: number): number {
  if (available >= text.length) return text.length - dangling(text);
  const cut = segmenter?.segment(text).containing(available)?.index ?? available;
  const start = text.lastIndexOf('\n', cut - 1) + 1;
  const fence = /^ {0,3}(`+|~+)$/.exec(text.slice(start, cut))?.[1];
  return fence !== undefined && text[cut] === fence[0] ? start : cut;
}

/** A batch keeps its first arrival’s deadline, so new text never prolongs a reveal already underway. */
export class StreamReveal {
  #target: string;
  #complete: number;
  #arrivals: Arrival[] = [];

  constructor(text: string) {
    this.#target = text;
    this.#complete = text.length;
  }

  get target(): string { return this.#target; }
  get pending(): boolean { return this.#arrivals.length > 0; }

  flush(text: string): void {
    this.#target = text;
    this.#complete = text.length;
    this.#arrivals = [];
  }

  append(text: string, at: number): void {
    const length = text.length - this.#target.length;
    const latest = this.#arrivals.at(-1);
    if (latest !== undefined && at - latest.at < ARRIVAL_BATCH_MS) latest.length += length;
    else this.#arrivals.push({ at, length });
    this.#target = text;
  }

  sample(now: number, shown: string): string {
    let available = this.#complete;
    let matured = 0;
    for (const arrival of this.#arrivals) {
      const elapsed = Math.max(0, now - arrival.at);
      const progress = Math.min(1, elapsed / HORIZON_MS);
      available += Math.ceil(arrival.length * progress);
      if (progress === 1) {
        this.#complete += arrival.length;
        matured += 1;
      }
    }
    if (matured > 0) this.#arrivals.splice(0, matured);
    const cut = visibleCut(this.#target, available);
    // The new suffix may complete a grapheme whose earlier part is already on screen.
    return cut < shown.length ? shown : this.#target.slice(0, cut);
  }
}
