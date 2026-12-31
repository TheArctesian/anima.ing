import { needsNewerHub, type HubError, type HubResult } from '$lib/hub/hub';
import type { DnsAccount, DnsCalls, DnsChange, DnsProvider, DnsRecord, NewConnection, WantedChange } from './api';
import { domainOf, holderOf, type Domain } from './grouping';
import { draftFor, type RecordDraft } from './dialogs/draft';
import type { ApplicationRoute } from '../api';

export type RecordsRead =
  | { readonly status: 'loading' }
  | { readonly status: 'ready'; readonly records: readonly DnsRecord[] }
  | { readonly status: 'failed'; readonly problem: string };

export type DnsDialog =
  | { readonly kind: 'choose' }
  | { readonly kind: 'connect'; readonly provider: DnsProvider; readonly replaces: string | null }
  | { readonly kind: 'manage'; readonly account: string }
  | { readonly kind: 'record'; readonly domain: Domain; readonly draft: RecordDraft; readonly problem?: string }
  | { readonly kind: 'review'; readonly change: DnsChange };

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
  dialog = $state.raw<DnsDialog | null>(null);
  /** The key of the domain whose records show. */
  zone = $state<string | null>(null);
  /** What the last action did. */
  note = $state('');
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

  /** A provider does not answer for an account, so its domains are not here. */
  get stopped(): boolean {
    return Object.keys(this.faults).length > 0;
  }

  holder(name: string): Domain | undefined {
    return holderOf(name, this.domains);
  }

  recordsFor(name: string): readonly DnsRecord[] | undefined {
    const domain = this.holder(name);
    return domain && this.recordsOf(domain);
  }

  enter(domain: Domain): void {
    this.zone = domain.key;
    void this.readRecords(domain);
  }

  /** The record that lets the route start: straight to its review when the hub knows each part of it. */
  async propose(route: ApplicationRoute, routes: readonly ApplicationRoute[]): Promise<void> {
    const domain = this.holder(route.name);
    if (domain === undefined || route.proof === 'PROVEN') return;
    await this.readRecords(domain);
    const draft = draftFor(route, routes, this.recordsOf(domain) ?? []);
    if (draft.value === '') this.dialog = { kind: 'record', domain, draft };
    else await this.review(domain, draft);
  }

  /** Prepares the change and shows it. A refusal goes back to the form in the words of the hub. */
  async review(domain: Domain, draft: RecordDraft): Promise<void> {
    const { kind, name, value, replaces } = draft;
    const wanted = replaces === null
      ? { action: 'CREATE' as const, kind, name, value }
      : { action: 'REPLACE' as const, record: replaces.id, value, ttl: replaces.content.ttl, proxied: replaces.content.proxied };
    const answer = await this.prepare({ account: domain.account, domain: domain.id, ...wanted });
    this.dialog = answer.ok ? { kind: 'review', change: answer.value } : { kind: 'record', domain, draft, problem: answer.error.message };
  }

  async remove(domain: Domain, record: DnsRecord): Promise<void> {
    const answer = await this.prepare({ account: domain.account, domain: domain.id, action: 'REMOVE', record: record.id });
    if (answer.ok) this.dialog = { kind: 'review', change: answer.value };
    else this.note = answer.error.message;
  }

  /** Opens a change that a link names. */
  async openChange(id: string): Promise<void> {
    const answer = await this.calls.change(id);
    if (answer.ok) this.dialog = { kind: 'review', change: answer.value };
    else this.note = answer.error.message;
  }

  look(id: string): Promise<HubResult<DnsChange>> {
    return this.calls.change(id);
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
