import type { Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';

// Synthetic routes, domains and DNS records. No provider is called: every answer comes from this file.

export const NOW = '2027-01-01T14:02:00Z';
export const ADDRESS = '203.0.113.20';
const MACHINES = [['device-atlas', 'atlas'], ['device-porch', 'porch-pi'], ['device-studio', 'studio']] as const;

const base = {
  access: 'PRIVATE', applicationId: 'app-synthetic', listenPort: null, protocol: null, redirectTo: null, proof: 'PROVEN', failedReads: 0,
  proofRecordName: null, proofRecordValue: null, machineConsent: true, certificateNotAfter: '2027-03-02T09:00:00Z', waitsFor: null,
  checkedAt: '2027-01-01T14:00:00Z', requests: 0, bytesIn: 0, bytesOut: 0, refused: 0, createdAt: '2026-12-20T09:00:00Z',
};
const web = (name: string, deviceId: string, port: number, more: object = {}) => ({ ...base, id: `route-${name}`, name, deviceId, port, kind: 'WEB', ...more });
export const ROUTES = [
  web('files.example.net', 'device-porch', 8080),
  web('git.example.com', 'device-studio', 3000, { certificateNotAfter: '2027-01-10T09:00:00Z' }),
  web('home.attic.example', 'device-porch', 8123),
  web('media.example.com', 'device-atlas', 8096),
  web('notes.example.net', 'device-porch', 5230, { access: 'PUBLIC', machineConsent: false, certificateNotAfter: null, waitsFor: 'MACHINE_CONSENT' }),
  web('photos.example.com', 'device-atlas', 2283, { access: 'PUBLIC', proof: 'LOST', failedReads: 3, waitsFor: 'PROOF' }),
  web('wiki.example.com', 'device-studio', 3001, { proof: 'WAITING', certificateNotAfter: null, waitsFor: 'PROOF' }),
  { ...base, id: 'route-go', name: 'go.example.net', deviceId: 'device-porch', port: null, kind: 'REDIRECT', redirectTo: 'https://media.example.com/' },
  { ...base, id: 'route-mail', name: 'mail.example.com', deviceId: 'device-porch', port: 993, listenPort: 993, kind: 'TCP_STREAM', protocol: 'imaps', certificateNotAfter: null },
];

const ACCOUNT = { id: 'account-home', label: 'Home', fault: null, connectedAt: '2026-12-20T09:00:00Z', provider: { key: 'cloudflare', name: 'Cloudflare' } };
const DOMAINS = [['example.com', 'ACTIVE'], ['example.net', 'ACTIVE'], ['harbour.example', 'PENDING'], ['lantern.example', 'ACTIVE'], ['orchard.example', 'PAUSED']]
  .map(([name, state]) => ({ id: `zone-${String(name)}`, name, state, owner: 'Home' }));
const content = (kind: string, name: string, value: string) => ({ kind, name, value, ttl: null, proxied: false });
const record = (kind: string, name: string, value: string, madeByAnima = false) => ({ id: `${kind}-${name}`, madeByAnima, content: content(kind, name, value) });
const RECORDS: Record<string, unknown[]> = {
  'zone-example.com': [
    record('A', 'git.example.com', ADDRESS, true), record('A', 'media.example.com', ADDRESS, true), record('A', 'photos.example.com', '198.51.100.7'),
    record('CNAME', 'www.example.com', 'example.com'), record('MX', 'example.com', '10 mail.example.org'), record('TXT', 'example.com', 'v=spf1 include:example.org ~all'),
  ],
  'zone-example.net': [record('A', 'files.example.net', ADDRESS, true), record('A', 'go.example.net', ADDRESS, true), record('A', 'notes.example.net', ADDRESS, true)],
};
const WAITING = {
  id: 'change-1', account: ACCOUNT.id, domain: 'zone-example.com', domainName: 'example.com', action: 'CREATE', digest: 'a'.repeat(64),
  state: 'WAITING', fault: null, byPerson: false, expiresAt: '2027-01-01T14:26:00Z', before: null, after: content('A', 'paperless.example.com', ADDRESS),
};

export type DnsState = 'connected' | 'unconnected' | 'stopped';
export interface SyntheticDns {
  /** The variables of each write, by its operation. */
  readonly writes: (readonly [string, unknown])[];
  /** The answer to an approval in place of the good one. */
  refusal: object | null;
}

export async function serveRoutes(page: Page, state: DnsState = 'connected'): Promise<SyntheticDns> {
  const seen: SyntheticDns = { writes: [], refusal: null };
  let connected = state !== 'unconnected';
  let stopped = state === 'stopped';
  let changes = connected && !stopped ? [WAITING] : [];
  const answers: Record<string, (variables: Record<string, unknown>) => object> = {
    ApplicationRoutes: () => ({ applicationRoutes: ROUTES, devices: { edges: MACHINES.map(([id, name]) => ({ node: { id, name } })) } }),
    DnsAccounts: () => ({ dnsProviders: [{ key: 'cloudflare', name: 'Cloudflare', tokenLink: 'https://dash.cloudflare.com/profile/api-tokens' }], dnsAccounts: connected ? [ACCOUNT] : [] }),
    DnsDomains: () => ({ dnsDomains: DOMAINS }),
    DnsRecords: ({ domain }) => ({ dnsRecords: RECORDS[String(domain)] ?? [] }),
    DnsChanges: () => ({ dnsChanges: changes }),
    DnsChange: () => ({ dnsChange: WAITING }),
    ConnectDnsAccount: () => {
      connected = true;
      stopped = false;
      return { connectDnsAccount: ACCOUNT };
    },
    DisconnectDnsAccount: () => {
      connected = false;
      return { disconnectDnsAccount: ACCOUNT.id };
    },
    PrepareDnsChange: ({ input }) => {
      const { kind, name, value } = input as { kind: string; name: string; value: string };
      return { prepareDnsChange: { ...WAITING, id: 'change-2', byPerson: true, after: content(kind, name, value) } };
    },
    ApproveDnsChange: ({ input }) => {
      changes = [];
      return { approveDnsChange: { ...WAITING, id: (input as { id: string }).id, state: 'DONE' } };
    },
  };
  await onOperations(page, Object.keys(answers), (route) => {
    const { query, variables = {} } = route.request().postDataJSON() as { query: string; variables?: Record<string, unknown> };
    const name = /^\s*(?:query|mutation)\s+(\w+)/u.exec(query)?.[1] ?? '';
    if (query.trimStart().startsWith('mutation')) seen.writes.push([name, variables]);
    if (name === 'DnsDomains' && stopped) return route.fulfill({ json: { data: null, errors: [{ message: 'Cloudflare refused the token.', extensions: { code: 'CONFLICT' } }] } });
    if (name === 'ApproveDnsChange' && seen.refusal !== null) return route.fulfill({ json: { data: null, errors: [seen.refusal] } });
    return route.fulfill({ json: { data: answers[name]?.(variables) ?? {} } });
  });
  return seen;
}
