import { describe, expect, it } from 'vitest';
import { CONTAINERS, MACHINES } from './hosting.fixture';
import { inventoryCounts, placeGroups, type Narrowing, type Place } from './list';

const places: readonly Place[] = MACHINES.map((machine) => ({ ...machine, status: 'ready', problem: '', containers: CONTAINERS[machine.id] ?? [], updates: [] }));
const every: Narrowing = { search: '', machine: '', show: 'all', view: 'applications' };
const names = (narrowing: Narrowing, from: readonly Place[] = places) => placeGroups(from, narrowing).map((group) => [group.name, group.rows.map((row) => row.name)]);

describe('placeGroups (HSE-002)', () => {
  it('narrows the page to one machine', () => {
    expect(names({ ...every, machine: 'm-nas' })).toEqual([['nas', ['samba']]]);
  });

  it('shows only the rows that need the operator under Needs you, and counts them', () => {
    expect(names({ ...every, show: 'needs-you' })).toEqual([['nas', ['samba']]]);
    expect(inventoryCounts(placeGroups(places, every), [])).toEqual({ all: 3, needs: 1, unmanaged: 3 });
  });

  it('counts the containers with a newer image once the operator asked (HOST-021)', () => {
    const asked = places.map((place) => ({ ...place, updates: [{ containerId: 'a'.repeat(64), container: 'immich-server', image: 'x', state: 'NEWER_IMAGE' as const, reason: null, localDigest: null, registryDigest: null }] }));
    const pop = placeGroups(asked, every)[2];
    expect(pop?.rows.map((row) => row.newer)).toEqual([1, 0]);
    expect(placeGroups(places, every)[2]?.rows[0]?.newer).toBeNull();
  });
});

it.each([false, true])('keeps project paths when folder and file labels are on different containers (reverse: %s)', (reverse) => {
  const split = places.map((place) => {
    const containers = place.containers.map((container) => ({
      ...container,
      composeWorkingDir: container.name === 'immich-server' ? '/srv/immich' : null,
      composeFiles: container.name === 'immich-redis' ? ['/srv/immich/compose.yaml'] : [],
    }));
    return { ...place, containers: reverse ? containers.reverse() : containers };
  });
  const project = placeGroups(split, every).flatMap((group) => group.rows).find((row) => row.name === 'immich');
  expect(project).toMatchObject({ folder: '/srv/immich', files: ['/srv/immich/compose.yaml'] });
});

describe('the mark of a row (HSE-020)', () => {
  it('draws each row with the brand mark of its program, else its first letter', () => {
    const marks = placeGroups(places, every).flatMap((group) => group.rows.map((row) => [row.name, row.mark]));
    expect(marks).toEqual([
      ['samba', { letter: 'S' }],
      ['immich', { icon: 'simple-icons:immich' }],
      ['watchtower', { icon: 'simple-icons:watchtower' }],
    ]);
  });
});

describe('inventoryCounts (HSE-002)', () => {
  it('counts five unread machines and a missing Android status once each, never as unmanaged applications', () => {
    const [first] = places;
    if (!first) throw new Error('Missing test machine');
    const failed = Array.from({ length: 5 }, (_, index) => ({
      ...first, id: String(index), status: 'failed' as const, containers: [], problem: 'No Docker',
    }));
    const groups = placeGroups(failed, every);
    expect(inventoryCounts(groups, [{ rows: 0, attention: true }])).toEqual({ all: 6, needs: 6, unmanaged: 0 });
    expect(placeGroups(failed, { ...every, show: 'needs-you' })).toEqual(groups);
    expect(placeGroups(failed, { ...every, show: 'not-managed' })).toEqual([]);
    expect(placeGroups(failed, { ...every, search: 'samba' })).toEqual(groups);
  });

  it('counts the visible rows of a paused phone and the selected machine only', () => {
    const groups = placeGroups(places, { ...every, machine: 'm-nas' });
    expect(inventoryCounts(groups, [])).toEqual({ all: 1, needs: 1, unmanaged: 1 });
    expect(inventoryCounts([], [{ rows: 2, attention: true }])).toEqual({ all: 2, needs: 2, unmanaged: 0 });
  });
});
