import { describe, expect, it } from 'vitest';
import { CONTAINERS, MACHINES } from '../hosting.fixture';
import { placeGroups } from '../list';
import type { AdoptedStatus } from './api';
import { CHOICES, adoptedInput, adoptedMessage, adoption, asksAdoption, offersActions, refusalMessage } from './adopted';

/** The row of the Compose project immich on pop-os, with the adoption and the managed application that the machine reports. */
function immich(adopted: boolean | null, managed: string | null = null) {
  const machine = MACHINES.find((place) => place.id === 'm-pop');
  if (machine === undefined) throw new Error('Missing machine');
  const containers = (CONTAINERS['m-pop'] ?? []).map((container) => container.composeProject === 'immich'
    ? { ...container, managedApplicationId: managed, composeAdopted: adopted, composeAdoptedWorkingDir: adopted === true ? '/srv/immich' : null, composeAdoptedFiles: adopted === true ? ['/srv/immich/compose.yaml'] : [] }
    : container);
  const row = placeGroups([{ ...machine, status: 'ready', problem: '', containers, updates: [] }], { search: '', machine: '', show: 'all', view: 'applications' })[0]?.rows.find((found) => found.name === 'immich');
  if (row === undefined) throw new Error('Missing row');
  return row;
}

const status = (change: Partial<AdoptedStatus>): AdoptedStatus => ({ id: 'a-1', deviceId: 'm-pop', project: 'immich', action: 'UP', pull: false, state: 'refused', reason: null, health: null, ...change });

describe('HOST-031: which controls a Compose project that Anima did not install offers', () => {
  it('offers the actions and the recorded paths when the machine reports the project adopted', () => {
    const row = immich(true);
    const state = adoption(row);
    expect(state).toBe('adopted');
    expect(state !== null && offersActions(state)).toBe(true);
    expect(state !== null && asksAdoption(state, null)).toBe(false);
    expect([row.adoptedFolder, row.adoptedFiles]).toEqual(['/srv/immich', ['/srv/immich/compose.yaml']]);
  });

  it('offers no action and asks for the adoption when the machine reports it not adopted', () => {
    const state = adoption(immich(false));
    expect(state).toBe('not-adopted');
    expect(state !== null && offersActions(state)).toBe(false);
    expect(state !== null && asksAdoption(state, null)).toBe(true);
  });

  it('offers the actions when the adoption is not known, and asks for the adoption only after a not_adopted refusal', () => {
    const state = adoption(immich(null));
    expect(state).toBe('unknown');
    expect(state !== null && offersActions(state)).toBe(true);
    expect(state !== null && asksAdoption(state, null)).toBe(false);
    expect(state !== null && asksAdoption(state, status({ reason: 'busy' }))).toBe(false);
    expect(state !== null && asksAdoption(state, status({ reason: 'not_adopted' }))).toBe(true);
  });

  it('gives none of these controls to a project that Anima installed, adopted or not', () => {
    expect(adoption(immich(true, 'app-1'))).toBeNull();
    expect(adoption(immich(null, 'app-1'))).toBeNull();
  });
});

describe('the request of each action', () => {
  it('asks for the newest images only with Update, which is an up', () => {
    const inputs = CHOICES.map(({ choice }) => adoptedInput('m-pop', 'immich', choice));
    expect(inputs.map(({ action, pull }) => [action, pull])).toEqual([['UP', false], ['STOP', false], ['RESTART', false], ['UP', true]]);
    expect(inputs.filter((input) => input.pull === true).every((input) => input.action === 'UP')).toBe(true);
  });
});

describe('the outcome in words', () => {
  it.each([
    ['not_adopted', 'The machine did not adopt this project. Adopt it at the machine, then try again.'],
    ['protected', 'The owner protected this project at the machine, so Anima does not change it.'],
    ['busy', 'The machine is busy with a container change or local maintenance. Try again when it is ready.'],
    ['applications_off', '"Manage applications" is off on this machine.'],
    ['some_new_code', 'The action failed (some new code).'],
  ])('says the refusal %s as a sentence', (reason, sentence) => {
    expect(refusalMessage(reason)).toBe(sentence);
    expect(adoptedMessage(status({ state: 'refused', reason }))).toBe(sentence);
  });

  it('says what was done and the health of the stack', () => {
    expect(adoptedMessage(status({ state: 'done', action: 'UP', pull: true, health: 'healthy' }))).toBe('Updated. The stack is healthy.');
    expect(adoptedMessage(status({ state: 'done', action: 'RESTART', health: 'unhealthy' }))).toBe('Restarted. A service of the stack is not healthy.');
    expect(adoptedMessage(status({ state: 'done', action: 'STOP', health: 'not_waited' }))).toBe('Stopped. Anima did not wait for its health.');
  });
});
