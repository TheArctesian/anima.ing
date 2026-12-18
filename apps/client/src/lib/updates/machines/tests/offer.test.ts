import { expect, it } from 'vitest';
import { firstChoices, notConnected, notConnectedLine, offerFor } from '../start/offer';
import { bannerLine } from '../banner/banner';
import { FIXTURE_MACHINES, machine, rollout } from './machines.fixture';

it('ROL-022: the offer is the highest release that a machine shows as "Update available", and its machines', () => {
  const offer = offerFor([...FIXTURE_MACHINES, machine('n', 'newer', 'AVAILABLE', { available: '0.3.0' })], null);
  expect(offer?.version).toBe('0.3.0');
  expect(offer?.takers.map((each) => each.name)).toEqual(['newer']);
  expect(offerFor(FIXTURE_MACHINES, null)?.takers.map((each) => each.name)).toEqual(['alpha', 'bravo', 'charlie', 'hub-box']);
});

it('ROL-022: no offer while a rollout is open, or when no machine can take a release', () => {
  expect(offerFor(FIXTURE_MACHINES, rollout())).toBeNull();
  expect(offerFor([machine('d', 'delta', 'UP_TO_DATE'), machine('h', 'held', 'HELD')], null)).toBeNull();
});

it('ROL-025: the machines that can be first are connected and are not the device of kind hub', () => {
  const offer = offerFor(FIXTURE_MACHINES, null);
  if (offer === null) throw new Error('no offer');
  expect(firstChoices(offer).map((each) => each.name)).toEqual(['alpha', 'bravo']);
  const spelled = offerFor([machine('a', 'alpha', 'AVAILABLE'), { ...machine('h', 'hub-two', 'AVAILABLE'), kind: ' Hub ' }], null);
  if (spelled === null) throw new Error('no offer');
  expect(firstChoices(spelled).map((each) => each.name)).toEqual(['alpha']);
});

it('ROL-039: the machines that are not connected are counted, with the words of the plan', () => {
  const offer = offerFor(FIXTURE_MACHINES, null);
  if (offer === null) throw new Error('no offer');
  expect(notConnected(offer).map((each) => each.name)).toEqual(['charlie']);
  expect(notConnectedLine(2)).toBe('2 machines are not connected. They update when they connect.');
  expect(notConnectedLine(1)).toBe('1 machine is not connected. It updates when it connects.');
  expect(notConnectedLine(0)).toBeNull();
});

it('UPD-004: the banner says the version and the number of machines, only while no rollout is open', () => {
  expect(bannerLine(FIXTURE_MACHINES, null, null)).toEqual({ version: '0.2.5', text: 'Anima 0.2.5 is available for 4 machines' });
  expect(bannerLine([machine('a', 'alpha', 'AVAILABLE')], null, null)?.text).toBe('Anima 0.2.5 is available for 1 machine');
  expect(bannerLine(FIXTURE_MACHINES, rollout(), null)).toBeNull();
  expect(bannerLine([machine('d', 'delta', 'UP_TO_DATE')], null, null)).toBeNull();
});

it('UPD-004: closing the banner hides it for that version, and a newer release shows it again', () => {
  expect(bannerLine(FIXTURE_MACHINES, null, '0.2.5')).toBeNull();
  expect(bannerLine([machine('n', 'newer', 'AVAILABLE', { available: '0.3.0' })], null, '0.2.5')?.version).toBe('0.3.0');
});
