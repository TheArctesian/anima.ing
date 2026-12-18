import type { RunUsage } from '$lib/agent-threads/live/details';
import type { ModelFacts } from '../facts';
import { memoryUsage } from './memory';

function snapshot(facts: ModelFacts | undefined): string {
  if (!facts) return '';
  const memory = memoryUsage({ residentBytes: facts.residentBytes, vram: facts.vram });
  if (!memory.length && facts.residentBytes) memory.push((facts.residentBytes / 2 ** 30).toFixed(1) + ' GiB resident');
  return memory.length ? 'At model refresh · ' + memory.join(' · ') : '';
}

function windowSize(tokens: number | null | undefined): string {
  return tokens ? tokens.toLocaleString() + ' token window' : '';
}

export function codeStats(usage: RunUsage | null | undefined, facts: ModelFacts | undefined): string {
  const counts = usage ? [
    usage.sessionTotal ? 'Session' : 'Runner report',
    usage.input.toLocaleString() + ' input tokens',
    usage.output.toLocaleString() + ' output tokens',
    usage.context === null ? '' : usage.context.toLocaleString() + ' in context',
  ] : [];
  return [...counts, windowSize(usage?.window ?? facts?.context), snapshot(facts)].filter(Boolean).join(' · ');
}

function duration(ms: number): string {
  return ms < 1000 ? String(Math.round(ms)) + ' ms' : (ms / 1000).toFixed(2) + ' s';
}

export interface ReplyStats {
  readonly timing: string;
  readonly details: string;
}

// Measure the request from dispatch to completion, including model loading and transport.
// The chat stream carries text fragments, which need not correspond to token boundaries.
export class ReplyClock {
  readonly #start = performance.now();
  #first?: number;

  receive(text: string): void {
    if (text) this.#first ??= performance.now();
  }

  finish(answer: string, facts: ModelFacts | undefined): ReplyStats {
    const elapsed = performance.now() - this.#start;
    const tokens = Math.ceil(answer.length / 4);
    const timing = [
      this.#first === undefined ? '' : 'First text in ' + duration(this.#first - this.#start),
      duration(elapsed) + ' total',
      elapsed > 0 ? 'Estimated ' + (tokens * 1000 / elapsed).toFixed(1) + ' tok/s overall' : '',
    ];
    const details = [
      'Estimated ' + tokens.toLocaleString() + ' output tokens at 4 characters per token',
      windowSize(facts?.context),
      snapshot(facts),
    ];
    return { timing: timing.filter(Boolean).join(' · '), details: details.filter(Boolean).join(' · ') };
  }
}
