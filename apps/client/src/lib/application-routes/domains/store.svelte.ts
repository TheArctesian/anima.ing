import { needsNewerHub, type HubError, type HubResult } from '$lib/hub/hub';
import type { DnsAccount, DnsCalls, DnsChange, DnsProvider, DnsRecord, NewConnection, WantedChange } from './api';
import { domainOf, type Domain } from './grouping';

export type RecordsRead =
  | { readonly status: 'loading' }
  | { readonly status: 'ready'; readonly records: readonly DnsRecord[] }
  | { readonly status: 'failed'; readonly problem: string };

/** The connected DNS accounts with their domains, and the DNS changes that wait for the person (HOST-076). It never holds a token. */
export class DomainsStore {
  status = $state<'idle' | 'loading' | 'ready' | 'failed'>('idle');
  problem = $state('');
  /** This hub is older than the page: it knows no DNS account. */
  olderHub = $state(false);
  providers = $state.raw<readonly DnsProvider[]>([]);
  accounts = $state.raw<readonly DnsAccount[]>([]);
  domains = $state.raw<readonly Domain[]>([]);
  /** Why the domains of an account are not here, by the ID of the account. */
  faults = $state.raw<Readonly<Record<string, string>>>({});
  records = $state.raw<Readonly<Record<string, RecordsRead>>>({});
  changes = $state.raw<readonly DnsChange[]>([]);
  private readonly calls: DnsCalls;
  private turn = 0;

  constructor(calls: DnsCalls) {
    this.calls = calls;
  }

  async load(): Promise<void> {
    const turn = ++this.turn;
    if (this.status !== 'ready') this.status = 'loading';
    const [accounts, changes] = await Promise.all([this.calls.accounts(), this.calls.changes()]);
    if (turn !== this.turn) return;
    if (!accounts.ok) {
      this.refused(accounts.error);
      return;
    }
    const reads = await Promise.all(accounts.value.dnsAccounts.map(async (account) => ({ account, read: await this.calls.domains(account.id) })));
    if (turn !== this.turn) return;
    this.providers = accounts.value.dnsProviders;
    this.accounts = accounts.value.dnsAccounts;
    this.domains = reads.flatMap(({ account, read }) => (read.ok ? read.value.map((domain) => domainOf(account, domain)) : []));
    this.faults = Object.fromEntries(reads.flatMap(({ account, read }) => (read.ok ? [] : [[account.id, read.error.message]])));
    if (changes.ok) this.changes = changes.value;
    this.records = {};
    this.problem = '';
    this.status = 'ready';
  }

  private refused(error: HubError): void {
    this.olderHub = needsNewerHub(error);
    this.problem = error.message;
    this.status = 'failed';
  }

  recordsOf(domain: Domain): readonly DnsRecord[] | undefined {
    const read = this.records[domain.key];
    return read?.status === 'ready' ? read.records : undefined;
  }

  async readRecords(domain: Domain, again = false): Promise<void> {
    const known = this.records[domain.key];
    if (known?.status === 'loading' || (known?.status === 'ready' && !again)) return;
    const turn = this.turn;
    this.records = { ...this.records, [domain.key]: { status: 'loading' } };
    const answer = await this.calls.records(domain.account, domain.id);
    if (turn !== this.turn) return;
    const read: RecordsRead = answer.ok ? { status: 'ready', records: answer.value } : { status: 'failed', problem: answer.error.message };
    this.records = { ...this.records, [domain.key]: read };
  }

  async connect(connection: NewConnection): Promise<HubResult<DnsAccount>> {
    const answer = await this.calls.connect(connection);
    if (answer.ok) await this.load();
    return answer;
  }

  async disconnect(id: string): Promise<HubResult<unknown>> {
    const answer = await this.calls.disconnect(id);
    if (answer.ok) await this.load();
    return answer;
  }

  async prepare(change: WantedChange): Promise<HubResult<DnsChange>> {
    const answer = await this.calls.prepare(change);
    if (answer.ok) this.changes = [...this.changes, answer.value];
    return answer;
  }

  /** After a write the records of the domain are read again, so the page shows what the provider has. */
  async approve(change: DnsChange, totpCode: string | null): Promise<HubResult<DnsChange>> {
    const answer = await this.calls.approve(change, totpCode);
    if (!answer.ok) return answer;
    this.changes = this.changes.filter((each) => each.id !== change.id);
    const domain = this.domains.find((each) => each.account === change.account && each.id === change.domain);
    if (domain !== undefined) await this.readRecords(domain, true);
    return answer;
  }
}
