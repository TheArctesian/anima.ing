import { SvelteSet } from 'svelte/reactivity';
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
  /** The accounts or their domains are on their way, also after a new connection. */
  reading = $state(false);
  /** This hub is older than the page: it knows no DNS account. */
  olderHub = $state(false);
  providers = $state.raw<readonly DnsProvider[]>([]);
  accounts = $state.raw<readonly DnsAccount[]>([]);
  domains = $state.raw<readonly Domain[]>([]);
  /** Why the domains of an account are not here, by the ID of the account. */
  faults = $state.raw<Readonly<Record<string, string>>>({});
  records = $state.raw<Readonly<Record<string, RecordsRead>>>({});
  changes = $state.raw<readonly DnsChange[]>([]);
  /** The key of the domain whose records show. */
  zone = $state<string | null>(null);
  /** What the last action did. */
  note = $state('');
  #dialog = $state.raw<DnsDialog | null>(null);
  /** Counts what the person opened and closed, so that a late answer never takes the place of a newer dialog. */
  private openings = 0;
  private readonly prepared = new SvelteSet<string>();
  private readonly calls: DnsCalls;
  private turn = 0;

  constructor(calls: DnsCalls) {
    this.calls = calls;
  }

  get dialog(): DnsDialog | null {
    return this.#dialog;
  }

  set dialog(next: DnsDialog | null) {
    this.openings += 1;
    this.#dialog = next;
  }

  /** This page prepared the change. The hub cannot say that: it knows only the sign-in. */
  preparedHere(id: string): boolean {
    return this.prepared.has(id);
  }

  async load(): Promise<void> {
    const turn = ++this.turn;
    this.reading = true;
    if (this.status !== 'ready') this.status = 'loading';
    const [accounts, changes] = await Promise.all([this.calls.accounts(), this.calls.changes()]);
    if (turn !== this.turn) return;
    if (!accounts.ok) {
      this.refused(accounts.error);
      return;
    }
    const { dnsAccounts, dnsProviders } = accounts.value;
    this.providers = dnsProviders;
    this.accounts = dnsAccounts;
    this.domains = this.domains.filter(({ account }) => dnsAccounts.some(({ id }) => id === account));
    if (changes.ok) this.changes = changes.value;
    const reads = await Promise.all(dnsAccounts.map(async (account) => ({ account, read: await this.calls.domains(account.id) })));
    if (turn !== this.turn) return;
    this.domains = reads.flatMap(({ account, read }) => (read.ok ? read.value.map((domain) => domainOf(account, domain)) : []));
    this.faults = Object.fromEntries(reads.flatMap(({ account, read }) => (read.ok ? [] : [[account.id, read.error.message]])));
    this.records = {};
    this.problem = '';
    this.status = 'ready';
    this.reading = false;
  }

  /** A provider does not answer for an account, so its domains are not here. */
  get stopped(): boolean {
    return Object.keys(this.faults).length > 0;
  }

  /** The account, and the owner of the domain, where the name of the domain alone fits more than one. */
  whichOne(change: Pick<DnsChange, 'account' | 'domain' | 'domainName'>): readonly string[] {
    const account = this.accounts.length > 1 ? this.accounts.find(({ id }) => id === change.account)?.label : undefined;
    const equal = this.domains.filter(({ name }) => name === change.domainName);
    const owner = equal.length > 1 ? equal.find((each) => each.account === change.account && each.id === change.domain)?.owner : undefined;
    return [account ?? '', owner === account ? '' : (owner ?? '')].filter((part) => part !== '');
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
    const openings = ++this.openings;
    await this.readRecords(domain);
    if (openings !== this.openings) return;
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
    const openings = ++this.openings;
    const answer = await this.prepare({ account: domain.account, domain: domain.id, ...wanted });
    if (openings !== this.openings) {
      if (!answer.ok) this.note = answer.error.message;
      return;
    }
    this.dialog = answer.ok ? { kind: 'review', change: answer.value } : { kind: 'record', domain, draft, problem: answer.error.message };
  }

  async remove(domain: Domain, record: DnsRecord): Promise<void> {
    const openings = ++this.openings;
    const answer = await this.prepare({ account: domain.account, domain: domain.id, action: 'REMOVE', record: record.id });
    this.arrived(answer, openings);
  }

  /** Opens a change that a link names. */
  async openChange(id: string): Promise<void> {
    const openings = ++this.openings;
    this.arrived(await this.calls.change(id), openings);
  }

  /** A change that comes too late for its review stays in the list of the waiting changes. */
  private arrived(answer: HubResult<DnsChange>, openings: number): void {
    if (!answer.ok) this.note = answer.error.message;
    else if (openings === this.openings) this.dialog = { kind: 'review', change: answer.value };
  }

  async look(id: string): Promise<HubResult<DnsChange>> {
    const answer = await this.calls.change(id);
    if (answer.ok) this.ended(answer.value);
    return answer;
  }

  private refused(error: HubError): void {
    this.olderHub = needsNewerHub(error);
    this.problem = error.message;
    this.status = 'failed';
    this.reading = false;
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
    if (answer.ok) void this.load();
    return answer;
  }

  async prepare(change: WantedChange): Promise<HubResult<DnsChange>> {
    const answer = await this.calls.prepare(change);
    if (answer.ok) {
      this.prepared.add(answer.value.id);
      this.changes = [...this.changes, answer.value];
    }
    return answer;
  }

  async approve(change: DnsChange, totpCode: string | null): Promise<HubResult<DnsChange>> {
    const answer = await this.calls.approve(change, totpCode);
    if (answer.ok) this.ended(answer.value);
    return answer;
  }

  /** After a write the records of the domain are read again, so the page shows what the provider has. */
  private ended(change: DnsChange): void {
    if (change.state === 'WAITING') return;
    this.changes = this.changes.filter((each) => each.id !== change.id);
    const domain = this.domains.find((each) => each.account === change.account && each.id === change.domain);
    if (domain !== undefined) void this.readRecords(domain, true);
  }
}
