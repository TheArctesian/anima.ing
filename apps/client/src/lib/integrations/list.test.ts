import { expect, it } from 'vitest';
import { aBot } from '$lib/code/bots/bots.fixture';
import type { Account, Provider, Server } from '$lib/devices/own-cloud/api';
import { account } from '$lib/sources/sources.fixture';
import { agentRows, cloudRows, grouped, readingRows, shownRows, sourceRows } from './list';

const HUB = { anyDevice: false, deviceId: null, folder: null } as unknown as ReturnType<typeof aBot>['place'];
const NODES = new Map([['d-1', 'studio-mac']]);
const provider = (key: string, name: string): Provider => ({ key, name, fields: [] });
const cloud = (id: string, key: string, more: Partial<Account> = {}): Account => ({
  id, label: `Work ${id}`, state: 'CONNECTED', fault: null, currency: 'EUR', monthlyLimit: null, mostServers: null, monthlyCost: 0, unpricedServers: 0,
  provider: { key, name: key, sizedByHand: false }, ...more,
});
const server = (id: string, of: string) => ({ id, account: { id: of } }) as Server;

it('ITG-001: an agent is connected with a copy on the hub, and needs attention when a bot on the hub waits for one', () => {
  const copy = { program: 'codex' as const, deviceId: 'd-1', copiedAt: '2026-12-08T08:00:00Z' };
  const read = (signIns: Parameters<typeof agentRows>[0]['signIns'], bots = [aBot({ place: HUB })]) => agentRows({ signIns, bots, nodes: NODES }).map(({ name, standing, line }) => [name, standing, line]);
  expect(read([copy])).toEqual([['Claude Code', 'attention', '1 bot on the hub needs it'], ['Codex', 'connected', 'Copied from studio-mac']]);
  expect(read([], [aBot()])[0]?.[1], 'a bot on a node uses the sign-in there').toBe('off');
  expect(read(null)[0]?.[1], 'not read is not "not connected"').toBe('unknown');
});

it('ITG-001: each source of the hub has a row, and one that the page does not know goes to Other', () => {
  const rows = sourceRows([
    { key: 'github', name: 'GitHub', accounts: [account('a', 'Personal'), account('b', 'Work', { health: 'NEEDS_RECONNECT' })] },
    { key: 'dawarich', name: 'Dawarich', accounts: [] },
    { key: 'strava', name: 'Strava', accounts: [account('c', 'Runs')] },
  ]);
  expect(rows.map(({ id, group, standing, line }) => [id, group, standing, line])).toEqual([
    ['source-github', 'Code', 'attention', 'Work: Needs reconnect'],
    ['source-dawarich', 'Location', 'off', 'Not connected'],
    ['source-strava', 'Other', 'connected', 'Runs'],
  ]);
});

it('ITG-001: a cloud counts its own accounts and servers only, and says why it fails', () => {
  const providers = [provider('hetzner', 'Hetzner Cloud'), provider('vultr', 'Vultr'), provider('aws', 'Amazon Web Services')];
  const rows = cloudRows({ providers, accounts: [cloud('1', 'hetzner'), cloud('2', 'vultr', { state: 'FAILING', fault: 'Vultr refused the key.' })], servers: [server('s1', '1'), server('s2', '2')] });
  expect(rows.map(({ standing, line }) => [standing, line])).toEqual([['connected', 'Work 1, 1 server'], ['attention', 'Vultr refused the key.'], ['off', 'Your own account']]);
});

it('ITG-009: the filters and the search leave the rows that fit, in the groups of the page', () => {
  const rows = [
    ...cloudRows({ providers: [provider('hetzner', 'Hetzner Cloud'), provider('vultr', 'Vultr')], accounts: [cloud('1', 'hetzner', { state: 'FAILING' })], servers: [] }),
    ...sourceRows([{ key: 'github', name: 'GitHub', accounts: [account('a', 'Personal')] }]),
    ...agentRows({ signIns: [], bots: [aBot({ place: HUB })], nodes: NODES }),
  ];
  const names = (...args: [Parameters<typeof shownRows>[1], string]) => shownRows(rows, ...args).map((row) => row.name);
  expect(names('connected', ''), 'a failing account is connected; an agent with no copy is not').toEqual(['Hetzner Cloud', 'GitHub']);
  expect(names('attention', '')).toEqual(['Hetzner Cloud', 'Claude Code']);
  expect(names('all', ' VUL ')).toEqual(['Vultr']);
  expect(grouped(rows).map(({ group }) => group)).toEqual(['Coding agents', 'Code', 'Clouds']);
});

it('UI-014: each cloud and reading service of the hub shows its brand mark, and one with no mark shows its letter', () => {
  const clouds = ['hetzner', 'digitalocean', 'vultr', 'aws', 'azure', 'google', 'ovhcloud', 'proxmox'];
  const rows = [...cloudRows({ providers: clouds.map((key) => provider(key, key)), accounts: [], servers: [] }), ...readingRows([])];
  expect(rows.filter(({ mark }) => 'letter' in mark).map(({ name }) => name)).toEqual([]);
  expect(cloudRows({ providers: [provider('new', 'Newcloud')], accounts: [], servers: [] })[0]?.mark).toEqual({ letter: 'N' });
});
