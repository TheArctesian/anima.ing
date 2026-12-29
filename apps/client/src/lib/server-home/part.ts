import type { HubError, HubResult } from '$lib/hub/hub';
import type { Part, Sampled, UnreadReason } from './home';

/** One answer of the hub with the time it came; null while the client has not asked. */
export type Read<T> = { readonly at: number; readonly result: HubResult<T> } | null;

const REASONS: Partial<Readonly<Record<HubError['code'], UnreadReason>>> = {
  unreachable: 'hub-unreachable',
  UNAVAILABLE: 'machine-away',
  UNAUTHENTICATED: 'not-allowed',
  FORBIDDEN: 'not-allowed',
};

/** The part that `make` finds in a read; `make` gives null when the machine did not report it. */
export function partOf<T, U>(read: Read<T>, make: (value: T) => U | null): Part<U> {
  if (read === null) return { state: 'unavailable', reason: 'not-asked' };
  if (!read.result.ok) {
    const { code } = read.result.error;
    return code === 'unserved' ? { state: 'unsupported' } : { state: 'unavailable', reason: REASONS[code] ?? 'failed' };
  }
  const value = make(read.result.value);
  return value === null ? { state: 'unavailable', reason: 'not-reported' } : { state: 'known', at: read.at, value };
}

export function sampled<T>(part: Part<T>): part is Sampled<T> {
  return part.state === 'known' || part.state === 'stale';
}

export function valueOf<T>(part: Part<T>): T | null {
  return sampled(part) ? part.value : null;
}

/** A known part as an old one, no newer than `at`. */
export function aged<T>(part: Part<T>, at: number | null): Part<T> {
  return part.state === 'known' ? { ...part, state: 'stale', at: Math.min(part.at, at ?? part.at) } : part;
}

/** The last good value, marked as old, in place of a part that could not be read now. */
export function keepLast<T>(last: Part<T> | undefined, next: Part<T>): Part<T> {
  return next.state === 'unavailable' && last !== undefined && sampled(last) ? aged(last, null) : next;
}

/** The whole seconds since a part was sampled; null when it has no value. */
export function partAge(part: Part<unknown>, now: Date): number | null {
  return sampled(part) ? Math.max(0, Math.floor(now.getTime() / 1000) - part.at) : null;
}

/** The whole seconds of a hub time; null when it cannot be read. */
export function secondsOf(time: string | null | undefined): number | null {
  const at = time == null ? Number.NaN : Date.parse(time);
  return Number.isNaN(at) ? null : Math.floor(at / 1000);
}
