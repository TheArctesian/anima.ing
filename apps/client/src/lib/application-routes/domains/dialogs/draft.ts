import type { DnsRecordKind } from '$lib/hub/generated/graphql';
import type { ApplicationRoute } from '../../api';
import type { DnsChange, DnsRecord } from '../api';

export const RECORD_KINDS: readonly DnsRecordKind[] = ['A', 'AAAA', 'CNAME', 'TXT'];

export interface RecordDraft {
  readonly kind: DnsRecordKind;
  readonly name: string;
  readonly value: string;
  /** The record whose value changes; null for a new one. */
  readonly replaces: DnsRecord | null;
  /** The route whose address the value was taken from. */
  readonly like?: string;
}

export const EMPTY_RECORD: RecordDraft = { kind: 'A', name: '', value: '', replaces: null };

export function draftOf(record: DnsRecord): RecordDraft {
  return { kind: record.content.kind as DnsRecordKind, name: record.content.name, value: record.content.value, replaces: record };
}

/**
 * A hosted hub proves a name with a TXT record that it knows whole. A hub that a person hosts does not know its own public
 * address, so the value is the address of a route that is proven already, and is empty when there is none.
 */
export function draftFor(route: ApplicationRoute, routes: readonly ApplicationRoute[], records: readonly DnsRecord[]): RecordDraft {
  if (route.proofRecordName !== null) {
    return { ...EMPTY_RECORD, kind: 'TXT', name: route.proofRecordName, value: route.proofRecordValue ?? '' };
  }
  const proven = new Set(routes.filter((each) => each.proof === 'PROVEN').map((each) => each.name.toLowerCase()));
  const known = records.find(({ content }) => content.kind === 'A' && !content.proxied && proven.has(content.name.toLowerCase()));
  if (known === undefined) return { ...EMPTY_RECORD, name: route.name };
  return { ...EMPTY_RECORD, name: route.name, value: known.content.value, like: known.content.name };
}

const VERBS = { CREATE: 'add', REPLACE: 'change', REMOVE: 'remove' } as const;

export function changeTitle(change: DnsChange, here: boolean): string {
  const verb = VERBS[change.action];
  if (!change.byPerson) return `A program asks to ${verb} a DNS record`;
  return `${here ? 'Your' : 'A'} request to ${verb} a DNS record waits`;
}

export function changeLine(change: DnsChange): string {
  const { before, after } = change;
  if (after === null) return `${before?.name ?? change.domainName}, now ${before?.value ?? ''}`;
  return `${after.name} to ${after.value}`;
}

export function changeQuestion(change: DnsChange): string {
  return `${{ CREATE: 'Add', REPLACE: 'Change', REMOVE: 'Remove' }[change.action]} this DNS record?`;
}

export function changeDone(change: DnsChange): string {
  const name = change.after?.name ?? change.before?.name ?? change.domainName;
  return `${{ CREATE: 'Added', REPLACE: 'Changed', REMOVE: 'Removed' }[change.action]} the DNS record of ${name}.`;
}

/** Whole minutes; null when the time to decide has ended. */
export function minutesLeft(change: DnsChange, now: number): number | null {
  const left = Date.parse(change.expiresAt) - now;
  return left <= 0 ? null : Math.max(1, Math.floor(left / 60_000));
}
