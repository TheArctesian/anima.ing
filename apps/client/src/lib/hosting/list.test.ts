import { describe, expect, it } from 'vitest';
import { CONTAINERS, MACHINES } from './hosting.fixture';
import { needingYou, placeGroups, type Narrowing, type Place } from './list';

const places: readonly Place[] = MACHINES.map((machine) => ({ ...machine, status: 'ready', problem: '', containers: CONTAINERS[machine.id] ?? [], updates: [] }));
const every: Narrowing = { search: '', machine: '', show: 'all', view: 'applications' };
const names = (narrowing: Narrowing, from: readonly Place[] = places) => placeGroups(from, narrowing).map((group) => [group.name, group.rows.map((row) => row.name)]);

describe('placeGroups (HSE-002)', () => {
  it('narrows the page to one machine', () => {
    expect(names({ ...every, machine: 'm-nas' })).toEqual([['nas', ['samba']]]);
  });

  it('shows only the rows that need the operator under Needs you, and counts them', () => {
    expect(names({ ...every, show: 'needs-you' })).toEqual([['nas', ['samba']]]);
    expect(needingYou(places, 'applications')).toBe(1);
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
