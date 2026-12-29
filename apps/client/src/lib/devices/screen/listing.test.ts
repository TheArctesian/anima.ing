import { afterEach, expect, it } from 'vitest';
import { DEFAULT_QUERY } from '../query';
import { manualClock } from '$lib/motion/loading/clock.fixture';
import { heldHub } from './held.fixture';
import { Listing } from './listing.svelte';
import { readings } from '../../metrics/bars/bars.fixture';
import { device } from './screen.fixture.svelte';

const settle = async () => {
  for (let round = 0; round < 6; round += 1) await Promise.resolve();
};

function listing() {
  const held = heldHub();
  return { held, listing: new Listing(held.hub, manualClock().clock) };
}

let open: Listing | undefined;

afterEach(() => {
  open?.stop();
  open = undefined;
});

it('DEV-001: stop, then start and load with the same query, fetches and shows the list again', async () => {
  const { held, listing: screen } = listing();
  open = screen;
  screen.start();
  void screen.load(DEFAULT_QUERY);
  held.held[0]?.release([device('a')]);
  await settle();
  screen.stop();
  screen.start();
  void screen.load(DEFAULT_QUERY);
  await settle();
  expect(held.held).toHaveLength(2);
  held.held[1]?.release([device('b')]);
  await settle();
  expect(screen.list?.devices.map((item) => item.id)).toEqual(['b']);
});

it('DEV-001: an answer that is in flight when the page stops shows nothing', async () => {
  const { held, listing: screen } = listing();
  open = screen;
  screen.start();
  void screen.load(DEFAULT_QUERY);
  screen.stop();
  held.held[0]?.release([device('a')]);
  await settle();
  expect(screen.list).toBeNull();
});

it('MET-007: a reading of a device listed with no metrics source loads the list again, so its row shows its bars', async () => {
  const { held, listing: screen } = listing();
  open = screen;
  screen.start();
  void screen.load(DEFAULT_QUERY);
  held.held[0]?.release([device('a', { metricsSource: 'NONE' })]);
  await settle();
  held.push('CardReadingsAdded', { metricsAdded: { deviceId: 'a', readings: readings() } });
  await settle();
  expect(held.held).toHaveLength(2);
  held.held[1]?.release([device('a', { metricsSource: 'DAEMON', readings: readings() })]);
  await settle();
  expect(screen.list?.devices[0]?.metricsSource).toBe('DAEMON');
});

it('MET-004: a reading of a device listed with its metrics source changes its readings and loads nothing', async () => {
  const { held, listing: screen } = listing();
  open = screen;
  screen.start();
  void screen.load(DEFAULT_QUERY);
  held.held[0]?.release([device('a', { metricsSource: 'DAEMON', readings: readings() })]);
  await settle();
  held.push('CardReadingsAdded', { metricsAdded: { deviceId: 'a', readings: readings({ cpuPercent: 91 }) } });
  await settle();
  expect(held.held).toHaveLength(1);
  expect(screen.list?.devices[0]?.readings?.cpuPercent).toBe(91);
});

it('DEV-002: duplicate pushes and unchanged inventory reads preserve the list and heartbeat bars', async () => {
  const { held, listing: screen } = listing();
  open = screen;
  screen.start();
  const row = () => device('a', { metricsSource: 'DAEMON', readings: readings() });
  const first = screen.load(DEFAULT_QUERY);
  held.held[0]?.release([row()]);
  await first;
  const original = screen.list;
  const bar = screen.beats.get('a');
  held.push('DeviceStatusChanged', { deviceStatusChanged: { deviceId: 'a', status: 'UP', at: 'now' } });
  held.push('CardReadingsAdded', { metricsAdded: { deviceId: 'a', readings: readings() } });
  expect(screen.list).toBe(original);
  const refresh = screen.load(DEFAULT_QUERY, 1);
  held.held[1]?.release([row()]);
  await refresh;
  expect(screen.list).toBe(original);
  expect(screen.beats.get('a')).toBe(bar);
});

it('keeps loaded pages and a newer reading while applying a settings edit to one device', async () => {
  const { held, listing: screen } = listing();
  open = screen;
  screen.start();
  const a = device('a', { metricsSource: 'DAEMON', readings: readings() });
  const first = screen.load(DEFAULT_QUERY);
  held.held[0]?.release([a], 'first');
  await first;
  const more = screen.loadMore();
  held.held[1]?.release([device('b')]);
  await more;
  const unchanged = screen.list?.devices[1];
  const refresh = screen.load(DEFAULT_QUERY, 1);
  held.held[2]?.release([{ ...a, name: 'Edited' }], 'new');
  await settle();
  expect(held.held[3]?.variables['after']).toBe('new');
  held.push('CardReadingsAdded', { metricsAdded: { deviceId: 'a', readings: readings({ cpuPercent: 91 }) } });
  held.held[3]?.release([device('b')]);
  await refresh;
  expect(screen.list?.devices[0]).toMatchObject({ name: 'Edited', readings: { cpuPercent: 91 } });
  expect(screen.list?.devices[1]).toBe(unchanged);
});
