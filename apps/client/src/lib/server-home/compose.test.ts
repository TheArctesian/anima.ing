import { describe, expect, it } from 'vitest';
import { placeGroups } from '$lib/hosting/list';
import { composeHome, type HubReads } from './compose';
import type { Home } from './home';
import { partAge, valueOf } from './part';
import { answered, container, DEVICE, drive, metrics, NOW, reads, refused, SECONDS } from './reads.fixture';

const home = (change: Partial<HubReads> = {}, last: Home | null = null): Home => composeHome(reads(change), NOW, last);
const level = (made: Home): string | undefined => valueOf(made.health)?.level;
const needs = (made: Home): readonly string[] => valueOf(made.needsYou)?.items.map((need) => need.id) ?? [];
const QUIET = answered({ metricsSource: 'DAEMON' as const, metricsStale: true, daemonVersion: null, lastAt: null });

describe('the health of a server', () => {
  it('is ok when each required part was read now, and names what it does not cover', () => {
    const made = home();
    expect(valueOf(made.health)).toEqual({ level: 'ok', reasons: [], notChecked: ['drive-health', 'data-volumes', 'backups'] });
    expect(valueOf(made.needsYou)).toEqual({ items: [], more: 0, complete: true });
  });

  it.each(['metrics', 'containers', 'osUpdate', 'daemon'] as const)('is unknown while %s is not read, failed or is not on the hub', (name) => {
    for (const read of [null, refused('unreachable'), refused('unserved')]) {
      const made = home({ [name]: read });
      expect(level(made)).toBe('unknown');
      expect(valueOf(made.needsYou)?.complete).toBe(false);
    }
  });

  it('says why a part was not read', () => {
    const parts = [null, refused('unserved'), refused('UNAVAILABLE'), refused('FORBIDDEN'), refused('INTERNAL')].map((read) => home({ containers: read }).apps);
    const unread = (reason: string) => ({ state: 'unavailable', reason });
    expect(parts).toEqual([unread('not-asked'), { state: 'unsupported' }, unread('machine-away'), unread('not-allowed'), unread('failed')]);
  });

  it('does not call the list whole when the hold of the hub was not read', () => {
    expect(valueOf(home({ work: null }).needsYou)?.complete).toBe(false);
  });

  it('is unknown for a part with its last good value, also when that value was good', () => {
    const made = home({ containers: refused('UNAVAILABLE') }, home());
    expect(made.apps).toMatchObject({ state: 'stale', at: SECONDS, value: { running: 1 } });
    expect(level(made)).toBe('unknown');
  });

  it('is unknown for an application whose state is unknown', () => {
    expect(level(home({ containers: answered([container('x', { state: 'UNKNOWN' })]) }))).toBe('unknown');
  });

  it('shows a problem although a different part was not read', () => {
    const made = home({ osUpdate: null, containers: answered([container('x', { state: 'DEAD' })]) });
    expect(level(made)).toBe('problem');
  });
});

describe('a machine that does not answer', () => {
  it('keeps its last report as old values with the time of the last sample', () => {
    const made = home({ daemon: QUIET });
    for (const part of [made.readings, made.apps, made.drives, made.agents, made.updates]) {
      expect(part).toMatchObject({ state: 'stale', at: SECONDS - 10 });
    }
    expect(needs(made)).toEqual(['machine-quiet']);
    expect(level(made)).toBe('attention');
  });

  it('is down by the hub, and restarting by its own notice', () => {
    const device = { id: DEVICE, name: 'homebox', status: 'DOWN' as const, expectedOfflineUntil: null };
    expect(needs(home({ device }))).toEqual(['machine-down']);
    const restarting = home({ device: { ...device, expectedOfflineUntil: '2026-12-29T16:05:00Z' } });
    expect(needs(restarting)).toEqual(['machine-restarting']);
    expect(level(restarting)).toBe('unknown');
  });
});

describe('the readings', () => {
  it('have the time of the sample, and are old after five minutes', () => {
    const now = home();
    expect(now.readings).toEqual({ state: 'known', at: SECONDS - 10, value: { cpu: 12.5, memoryPercent: 41, memoryUsed: 8000, memoryTotal: null, uptime: 90_000 } });
    expect(partAge(now.readings, NOW)).toBe(10);
    const old = home({ metrics: answered(metrics({}, '2026-12-29T15:54:59Z')) });
    expect(old.readings.state).toBe('stale');
    expect(level(old)).toBe('unknown');
  });

  it('do not take a number of an older sample', () => {
    const { series } = metrics({}, '2026-12-29T14:00:00Z');
    expect(valueOf(home({ metrics: answered(metrics({ series })) }).readings)).toMatchObject({ memoryUsed: null, uptime: null });
  });

  it('are not reported before the first sample', () => {
    expect(home({ metrics: answered(metrics({ readings: null })) }).readings).toEqual({ state: 'unavailable', reason: 'not-reported' });
    expect(partAge(home({ metrics: null }).readings, NOW)).toBeNull();
  });
});

describe('the applications', () => {
  it('have the state that the Hosting list gives them, trouble first', () => {
    const project = { composeProject: 'media', composeProjectState: 'PARTLY_RUNNING' } as const;
    const containers = [
      container('a'), container('paused', { state: 'PAUSED' }), container('sick', { health: 'UNHEALTHY' }),
      container('m-1', project), container('m-2', { ...project, state: 'EXITED' }),
      container('part', { managedApplicationId: 'app-1', composeProject: 'split', composeProjectState: 'FAILING' }),
      container('rest', { composeProject: 'split', composeProjectState: 'FAILING', state: 'DEAD' }),
    ];
    const made = valueOf(home({ containers: answered(containers) }).apps);
    expect(made?.items.map((item) => [item.name, item.state])).toEqual([
      ['split', 'failing'], ['sick', 'unhealthy'], ['media', 'partly-running'], ['paused', 'paused'], ['a', 'running'], ['split', 'running'],
    ]);
    expect(made).toMatchObject({ running: 2, stopped: 1, unhealthy: 3, unknown: 0, more: 0 });
    const place = { id: DEVICE, name: 'homebox', state: 'UP', status: 'ready', problem: '', containers, updates: [] } as const;
    const rows = placeGroups([place], { search: '', machine: '', show: 'all', view: 'applications' }).flatMap((group) => group.rows);
    const words = new Map(rows.map((each) => [each.selectionId, each.state.toLowerCase().replace(' ', '-')]));
    expect(made?.items.filter((item) => !item.id.startsWith('container:')).map((item) => [item.id, words.get(item.id)]))
      .toEqual(made?.items.filter((item) => !item.id.startsWith('container:')).map((item) => [item.id, item.state]));
  });

  it('are at most 64, and the rest is counted', () => {
    const containers = Array.from({ length: 70 }, (_, index) => container(`app-${String(index)}`));
    const made = valueOf(home({ containers: answered(containers) }).apps);
    expect([made?.items.length, made?.more, made?.running]).toEqual([64, 6, 70]);
  });
});

describe('the drives', () => {
  it('have the space of the data mount and never a health that the hub does not know', () => {
    const made = valueOf(home({ metrics: answered(metrics({ drives: [drive({ mounts: [
      { path: '/', usedBytes: 1, sizeBytes: 1, percent: 100 }, { path: '/persist', usedBytes: 400, sizeBytes: 1000, percent: 40 },
    ] })] })) }).drives);
    expect(made?.system).toEqual({ used: 400, available: 600, total: 1000 });
    expect(made?.volumes).toBeNull();
    expect(made?.disks[0]).toMatchObject({ kind: 'nvme', health: 'unknown', temperature: null });
  });

  it('are not reported when the hub knows no drive', () => {
    expect(home({ metrics: answered(metrics({ drives: [] })) }).drives).toEqual({ state: 'unavailable', reason: 'not-reported' });
  });

  it('need the person when the space is over the limit of the metrics', () => {
    const full = (percent: number) => home({ metrics: answered(metrics({ drives: [drive({ mounts: [{ path: '/persist', usedBytes: percent, sizeBytes: 100, percent }] })] })) });
    expect(needs(full(85))).toEqual([]);
    expect(needs(full(86))).toEqual(['space-low']);
  });
});

describe('the agents and the updates', () => {
  it('count only the threads of this machine, and say when the count is not whole', () => {
    const thread = (state: string, deviceId: string | null = DEVICE) => ({ state, deviceId });
    const nodes = [thread('working'), thread('starting'), thread('needs_you'), thread('idle'), thread('needs_you', 'other'), thread('needs_you', null)];
    expect(valueOf(home({ threads: answered({ nodes, pageInfo: { hasNextPage: false } }) }).agents)).toEqual({ working: 2, waiting: 1, complete: true });
    expect(valueOf(home({ threads: answered({ nodes, pageInfo: { hasNextPage: true } }) }).agents)?.complete).toBe(false);
    const strange = home({ threads: answered({ nodes: [thread('unknown')], pageInfo: { hasNextPage: false } }) });
    expect(valueOf(strange.agents)?.complete).toBe(false);
    expect(valueOf(strange.needsYou)?.complete).toBe(false);
  });

  it('show a staged release, a returned system, and nothing for a phase that is not known', () => {
    const update = (phase: string) => home({ osUpdate: answered({ phase, version: '20261228231306', installedVersion: '20261217033000' }) });
    expect(valueOf(update('staged').updates)).toEqual({ installed: '20261217033000', staged: '20261228231306', checkedAt: null, boot: 'current' });
    expect(needs(update('staged'))).toEqual(['update-ready']);
    expect(level(update('staged'))).toBe('ok');
    expect(needs(update('rolled-back'))).toEqual(['update-returned']);
    expect(update('other').updates).toEqual({ state: 'unavailable', reason: 'not-reported' });
  });

  it('say that the hub holds the machine off only until the end of the hold', () => {
    const held = (heldOffUntil: string) => home({ work: answered({ onAtMachine: true, onInHub: true, heldOffUntil, excluded: false }) });
    expect(needs(held('2026-12-29T16:30:00Z'))).toEqual(['work-held']);
    expect(needs(held('2026-12-29T15:30:00Z'))).toEqual([]);
  });
});
