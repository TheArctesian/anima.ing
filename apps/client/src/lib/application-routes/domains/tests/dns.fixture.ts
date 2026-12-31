import type { HubError, HubResult } from '$lib/hub/hub';
import type { DnsAccount, DnsCalls, DnsChange, DnsDomain, DnsRecord, NewConnection, WantedChange } from '../api';

const content = (kind: string, name: string, value: string) => ({ kind, name, value, ttl: null, proxied: false });
export const record = (kind: string, name: string, value: string, madeByAnima = false): DnsRecord => ({ id: `${kind}-${name}`, madeByAnima, content: content(kind, name, value) });

export const HOME: DnsAccount = { id: 'account-home', label: 'Home', fault: null, connectedAt: '2026-11-20T09:00:00Z', provider: { key: 'cloudflare', name: 'Cloudflare' } };
export const DOMAINS: readonly DnsDomain[] = [
  { id: 'zone-com', name: 'example.com', state: 'ACTIVE', owner: 'Home' },
  { id: 'zone-harbour', name: 'harbour.example', state: 'PENDING', owner: 'Home' },
];
/** What the change of the fixture writes. */
export const WRITTEN = content('A', 'paperless.example.com', '203.0.113.20');
export const CHANGE: DnsChange = {
  id: 'change-1', account: HOME.id, domain: 'zone-com', domainName: 'example.com', action: 'CREATE', digest: 'a'.repeat(64), state: 'WAITING',
  fault: null, byPerson: false, expiresAt: '2026-11-21T12:24:00Z', before: null, after: WRITTEN,
};

export interface FakeDns extends DnsCalls {
  accountList: readonly DnsAccount[];
  recordList: readonly DnsRecord[];
  asked: string[];
  sent: (NewConnection | WantedChange | { id: string; totpCode: string | null })[];
  fails: Partial<Record<keyof DnsCalls, HubError>>;
}

export function fakeDns(): FakeDns {
  function answer<T>(call: keyof DnsCalls, value: () => T): Promise<HubResult<T>> {
    calls.asked.push(call);
    const error = calls.fails[call];
    return Promise.resolve(error === undefined ? { ok: true, value: value() } : { ok: false, error });
  }
  const calls: FakeDns = {
    accountList: [HOME],
    recordList: [record('A', 'vault.example.com', '203.0.113.20', true), record('MX', 'example.com', '10 mail.example.org')],
    asked: [],
    sent: [],
    fails: {},
    accounts: () => answer('accounts', () => ({
      dnsProviders: [{ key: 'cloudflare', name: 'Cloudflare', tokenLink: 'https://dash.cloudflare.com/profile/api-tokens' }],
      dnsAccounts: [...calls.accountList],
    })),
    domains: () => answer('domains', () => DOMAINS),
    records: () => answer('records', () => calls.recordList),
    changes: () => answer('changes', () => [CHANGE]),
    change: () => answer('change', () => CHANGE),
    connect: (connection) => {
      calls.sent.push(connection);
      return answer('connect', () => HOME);
    },
    disconnect: () => answer('disconnect', () => {
      calls.accountList = [];
      return true;
    }),
    prepare: (change) => {
      calls.sent.push(change);
      return answer('prepare', () => ({ ...CHANGE, id: 'change-2', byPerson: true }));
    },
    approve: ({ id }, totpCode) => {
      calls.sent.push({ id, totpCode });
      return answer('approve', () => ({ ...CHANGE, id, state: 'DONE' as const }));
    },
  };
  return calls;
}
