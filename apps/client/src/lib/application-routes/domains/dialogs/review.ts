import type { DnsChange } from '../api';

type Content = NonNullable<DnsChange['after']>;

/** Who sees what, and for how long: a change can be in these parts alone. */
export function contentWay({ kind, ttl, proxied }: Content, provider: string): string {
  const time = ttl === null ? 'Automatic TTL' : `TTL ${String(ttl)} s`;
  if (kind === 'TXT' && !proxied) return `${time}.`;
  return `${time}. Visitors see ${proxied ? `an address of ${provider}` : 'this value'}.`;
}

/** The parts of a record that a new value changes; empty for a new record and a removal. */
export function changedParts({ before, after }: Pick<DnsChange, 'before' | 'after'>): string {
  if (before === null || after === null) return '';
  const parts = [
    before.value === after.value ? '' : 'The value',
    before.ttl === after.ttl ? '' : 'The TTL',
    before.proxied === after.proxied ? '' : 'What visitors see',
  ].filter((part) => part !== '');
  return parts.length === 0 ? 'Nothing' : parts.join(', ');
}

/** The hub knows a sign-in, not who uses it: a program on the computer of a person can use the sign-in of the command. */
export function askedBy(change: Pick<DnsChange, 'byPerson'>, here: boolean): string {
  if (here) return 'You, on this page';
  return change.byPerson ? 'A sign-in: you, or a program that uses it' : 'A program';
}

const ENDED: Record<DnsChange['state'], string> = {
  WAITING: 'This change still waits for your approval.',
  EXPIRED: 'The time to approve this change has ended. Nothing changed.',
  WRITING: 'The hub is writing this change now.',
  DONE: 'This change is done.',
  FAILED: 'Nothing changed at the provider.',
  UNKNOWN: 'The provider did not say whether the change arrived.',
};

export function outcome({ state, fault }: Pick<DnsChange, 'state' | 'fault'>): string {
  return fault ? `${ENDED[state]} ${fault}` : ENDED[state];
}
