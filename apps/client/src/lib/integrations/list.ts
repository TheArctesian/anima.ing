/**
 * The rows of Settings > Integrations (ITG-001): one for each agent program, source, cloud provider and reading
 * service that the hub knows, connected or not. Pure: a new source or provider of the hub gets its row with no change here.
 */
import type { SignInProgram } from '$lib/agent-threads/live/wire/sign-in';
import { programName } from '$lib/agent-threads/thread';
import type { BrandMark } from '$lib/brands/mark';
import type { AgentThreadLaunchProgram, Bot, HubSignIn } from '$lib/code/bots/api';
import { placeOf } from '$lib/code/bots/runner/runner';
import type { Account, Provider, Server } from '$lib/devices/own-cloud/api';
import { meaningOf, type ReadingAccount, servicesOf } from '$lib/library/accounts/providers';
import type { Source } from '$lib/sources/api';
import { LOCAL_PROGRAMS, type LocalStanding } from '$lib/code/sign-in/local-agents.svelte';
import { healthWords } from '$lib/sources/health';
import { type AgentAccount, summary } from './agents/account';
import type { IconName } from '$lib/icons/icons';

/** `unknown`: the hub did not say it yet, or the read failed. */
export type Standing = 'connected' | 'attention' | 'off' | 'unknown';
/** `local`: an agent program that signs in on the computer of the desktop app, not on the hub (THR-358). */
export type Kind = 'agent' | 'local' | 'source' | 'cloud' | 'reading';
export type Filter = 'all' | 'connected' | 'attention';

export interface Integration {
  /** `<kind>-<key>`: also its word in the address of the page (ITG-010). */
  readonly id: string;
  readonly kind: Kind;
  /** The key that the hub knows it by: a program, a source, a provider or a reading service. */
  readonly key: string;
  readonly group: Group;
  readonly name: string;
  readonly mark: BrandMark;
  readonly standing: Standing;
  /** One line of facts. */
  readonly line: string;
  /** The hub has an account of it, also when that account needs attention. */
  readonly held?: boolean;
}

export const PROGRAMS: readonly AgentThreadLaunchProgram[] = ['claude_code', 'codex'];
export const GROUPS = ['Coding agents', 'Code', 'Clouds', 'Books and films', 'Location', 'Other'] as const;
export type Group = (typeof GROUPS)[number];
export const GROUP_ICONS: Readonly<Record<Group, IconName>> = {
  'Coding agents': 'carbon:code', Code: 'carbon:branch', Clouds: 'carbon:cloud-upload', 'Books and films': 'carbon:book', Location: 'carbon:location', Other: 'carbon:link',
};

const SOURCE_GROUPS: Readonly<Record<string, Group>> = { github: 'Code', dawarich: 'Location' };
/** By the key of the hub. Dawarich keeps its letter: no package has its mark, and its own is under the AGPL (UI-014). */
const MARKS: Readonly<Record<string, BrandMark>> = {
  claude_code: { icon: 'simple-icons:claude' },
  codex: { icon: 'simple-icons:openai' },
  copilot: { code: 'copilot' },
  opencode: { code: 'opencode' },
  github: { icon: 'simple-icons:github' },
  hetzner: { icon: 'simple-icons:hetzner' },
  digitalocean: { icon: 'simple-icons:digitalocean' },
  vultr: { icon: 'simple-icons:vultr' },
  aws: { icon: 'simple-icons:amazonwebservices' },
  azure: { icon: 'simple-icons:microsoftazure' },
  google: { icon: 'simple-icons:googlecloud' },
  ovhcloud: { icon: 'simple-icons:ovh' },
  proxmox: { icon: 'simple-icons:proxmox' },
  Audible: { icon: 'simple-icons:audible' },
  Goodreads: { icon: 'simple-icons:goodreads' },
  Hardcover: { icon: 'upstream:hardcover' },
  Letterboxd: { icon: 'simple-icons:letterboxd' },
};

const NOT_READ = 'Not read yet';
const markOf = (key: string, name: string): BrandMark => MARKS[key] ?? { letter: name.charAt(0).toUpperCase() };
const count = (number: number, unit: string): string => `${String(number)} ${unit}${number === 1 ? '' : 's'}`;

/** The bots that run on the hub itself with `program`: they need its sign-in there (THR-264). */
export function botsOnHub(bots: readonly Bot[], program: string): readonly Bot[] {
  return bots.filter((bot) => bot.program === program && bot.place.deviceId === null && !bot.place.anyDevice);
}

export interface AgentFacts {
  readonly signIns: readonly HubSignIn[] | null;
  /** The accounts, in the place of the sign-ins; undefined for a hub that is older than them. */
  readonly accounts?: readonly AgentAccount[] | null | undefined;
  readonly bots: readonly Bot[];
  readonly nodes: ReadonlyMap<string, string>;
}

function agentState(program: AgentThreadLaunchProgram, { signIns, accounts, bots, nodes }: AgentFacts): Pick<Integration, 'standing' | 'line' | 'held'> {
  const held = accounts?.filter((each) => each.program === program) ?? [];
  if (held.length > 0) return { standing: held.some((each) => each.state === 'NEEDS_SIGN_IN') ? 'attention' : 'connected', line: summary(held, nodes), held: true };
  if (accounts === null || (accounts === undefined && signIns === null)) return { standing: 'unknown', line: NOT_READ };
  const copy = accounts === undefined ? signIns?.find((each) => each.program === program) : undefined;
  if (copy !== undefined) return { standing: 'connected', line: placeOf(copy, nodes) };
  const waiting = botsOnHub(bots, program).length;
  if (waiting === 0) return { standing: 'off', line: 'For bots and sessions on the hub' };
  return { standing: 'attention', line: `${count(waiting, 'bot')} on the hub ${waiting === 1 ? 'needs' : 'need'} it` };
}

export function agentRows(facts: AgentFacts): readonly Integration[] {
  return PROGRAMS.map((key) => {
    const name = programName(key);
    return { id: `agent-${key}`, kind: 'agent', key, group: 'Coding agents', name, mark: markOf(key, name), ...agentState(key, facts) };
  });
}

export const LOCAL_WORDS: Readonly<Record<LocalStanding, string>> = {
  signed_in: 'Signed in', signed_out: 'Not signed in', missing: 'Not installed', asking: 'Asking', unknown: 'Not known',
};

/** Not signed in is a choice of the person, so it never needs attention. */
export function localRows(standings: Readonly<Record<SignInProgram, LocalStanding>>): readonly Integration[] {
  return LOCAL_PROGRAMS.map((key) => {
    const name = programName(key);
    const stands = standings[key];
    const standing = stands === 'signed_in' ? 'connected' : stands === 'signed_out' || stands === 'missing' ? 'off' : 'unknown';
    return { id: `agent-${key}`, kind: 'local', key, group: 'Coding agents', name, mark: markOf(key, name), standing, line: `${LOCAL_WORDS[stands]} on this computer` };
  });
}

function sourceState({ accounts }: Source): Pick<Integration, 'standing' | 'line'> {
  const [first] = accounts;
  if (first === undefined) return { standing: 'off', line: 'Not connected' };
  const broken = accounts.find((account) => account.health === 'NEEDS_RECONNECT' || account.health === 'STALLED');
  if (broken !== undefined) return { standing: 'attention', line: `${broken.label}: ${healthWords(broken).name}` };
  return { standing: 'connected', line: accounts.length === 1 ? first.label : count(accounts.length, 'account') };
}

export function sourceRows(sources: readonly Source[]): readonly Integration[] {
  return sources.map((source) => ({
    id: `source-${source.key}`, kind: 'source', key: source.key, group: SOURCE_GROUPS[source.key] ?? 'Other', name: source.name,
    mark: markOf(source.key, source.name), ...sourceState(source),
  }));
}

export interface CloudFacts {
  readonly providers: readonly Provider[];
  readonly accounts: readonly Account[] | null;
  readonly servers: readonly Server[];
}

function cloudState(provider: Provider, { accounts, servers }: CloudFacts): Pick<Integration, 'standing' | 'line'> {
  if (accounts === null) return { standing: 'unknown', line: NOT_READ };
  const mine = accounts.filter((account) => account.provider.key === provider.key);
  const [first] = mine;
  if (first === undefined) return { standing: 'off', line: 'Your own account' };
  const failing = mine.find((account) => account.state === 'FAILING');
  if (failing !== undefined) return { standing: 'attention', line: failing.fault ?? `${provider.name} refused the credentials.` };
  const there = servers.filter((server) => mine.some((account) => account.id === server.account.id)).length;
  return { standing: 'connected', line: `${mine.length === 1 ? first.label : count(mine.length, 'account')}, ${count(there, 'server')}` };
}

export function cloudRows(facts: CloudFacts): readonly Integration[] {
  return facts.providers.map((provider) => ({
    id: `cloud-${provider.key}`, kind: 'cloud', key: provider.key, group: 'Clouds', name: provider.name,
    mark: markOf(provider.key, provider.name), ...cloudState(provider, facts),
  }));
}

function readingState(service: string, accounts: readonly ReadingAccount[] | null): Pick<Integration, 'standing' | 'line'> {
  if (accounts === null) return { standing: 'unknown', line: NOT_READ };
  const mine = accounts.filter((account) => account.provider === service);
  const [first] = mine;
  if (first === undefined) return { standing: 'off', line: 'For Library' };
  const broken = mine.find((account) => meaningOf(account).attention);
  if (broken !== undefined) return { standing: 'attention', line: `${broken.label}: ${meaningOf(broken).words}` };
  return { standing: 'connected', line: mine.length === 1 ? first.label : count(mine.length, 'account') };
}

/** The services that Library reads (ITG-014). `accounts` is null while the hub did not give them. */
export function readingRows(accounts: readonly ReadingAccount[] | null): readonly Integration[] {
  return servicesOf(accounts ?? []).map((service) => ({
    id: `reading-${service}`, kind: 'reading', key: service, group: 'Books and films', name: service, mark: markOf(service, service), ...readingState(service, accounts),
  }));
}

/** The rows that a filter and a search leave (ITG-009). An account that needs attention is connected too. */
export function shownRows(rows: readonly Integration[], filter: Filter, query: string): readonly Integration[] {
  const words = query.trim().toLowerCase();
  return rows.filter((row) => fits(row, filter) && row.name.toLowerCase().includes(words));
}

export function fits(row: Integration, filter: Filter): boolean {
  if (filter === 'all') return true;
  if (row.standing === 'attention') return filter === 'attention' || row.kind !== 'agent' || row.held === true;
  return filter === 'connected' && row.standing === 'connected';
}

/** What the page shows before the person chooses: the connected ones, then what needs them; the open one is always there. */
export function firstFilter(rows: readonly Integration[], open: Integration | undefined): Filter {
  if (open !== undefined && !fits(open, 'connected')) return 'all';
  return !rows.some((row) => fits(row, 'connected')) && rows.some((row) => fits(row, 'attention')) ? 'attention' : 'connected';
}

/** The groups that have a row, in the order of the page. */
export function grouped(rows: readonly Integration[]): readonly { readonly group: Group; readonly rows: readonly Integration[] }[] {
  return GROUPS.map((group) => ({ group, rows: rows.filter((row) => row.group === group) })).filter(({ rows: found }) => found.length > 0);
}
