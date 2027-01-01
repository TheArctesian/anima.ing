import type { ApplicationRoute } from '../api';
import { proofStatus, serving, type Tone } from '../route';
import type { DnsRecord } from './api';

/** The status of a row. `Online` says that the hub serves the name; it does not measure the application. */
export interface HostStatus {
  readonly label: 'Online' | 'Waiting' | 'Offline';
  readonly tone: Tone;
  /** What the hub waits for, or what it lost; empty when the hub serves the name. */
  readonly reason: string;
}

const ADDRESSES: readonly string[] = ['A', 'AAAA', 'CNAME'];
const same = (a: string, b: string): boolean => a.toLowerCase().replace(/\.$/u, '') === b.toLowerCase().replace(/\.$/u, '');

/** On a hub that a person hosts the address proves the name; on a hosted hub a TXT record does (R-366). */
function proofRecords(route: Pick<ApplicationRoute, 'name' | 'proofRecordName'>, records: readonly DnsRecord[]): DnsRecord[] {
  const { proofRecordName } = route;
  return records.filter(({ content }) =>
    proofRecordName === null
      ? ADDRESSES.includes(content.kind) && same(content.name, route.name)
      : content.kind === 'TXT' && same(content.name, proofRecordName));
}

/** The records of the domain are known, and the one that proves the route is not among them. */
export function lacksRecord(route: ApplicationRoute, records: readonly DnsRecord[] | undefined): boolean {
  return records !== undefined && route.proof !== 'PROVEN' && proofRecords(route, records).length === 0;
}

/** `records` is undefined until the hub read them: then only the hub's own word on the proof is known. */
function whyNotProven(route: ApplicationRoute, records: readonly DnsRecord[] | undefined): string {
  if (records === undefined) return proofStatus(route).label;
  const found = proofRecords(route, records);
  const [first] = found;
  if (first === undefined) return route.proofRecordName === null ? 'No DNS record yet' : 'No TXT record yet';
  if (route.proofRecordName !== null) return proofStatus(route).label;
  return `DNS says ${first.content.value}${found.length > 1 ? ` and ${String(found.length - 1)} more` : ''}`;
}

export function hostStatus(route: ApplicationRoute, records?: readonly DnsRecord[]): HostStatus {
  if (route.proof === 'LOST') return { label: 'Offline', tone: 'down', reason: whyNotProven(route, records) };
  if (route.proof === 'WAITING') return { label: 'Waiting', tone: 'degraded', reason: whyNotProven(route, records) };
  if (route.waitsFor === null) return { label: 'Online', tone: 'up', reason: '' };
  return { label: 'Waiting', tone: 'degraded', reason: route.waitsFor === 'PROOF' ? 'Waits for the hub' : serving(route).label };
}
