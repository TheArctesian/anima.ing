// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import { CONTAINERS, MACHINES, fakeHosting } from '../hosting.fixture';
import { placeGroups } from '../list';
import { HostingStore } from '../store.svelte';
import AdoptedProject from './AdoptedProject.svelte';
import { CONFIRM_SENTENCES, type Adoption } from './adopted';

let mounted: ReturnType<typeof mount> | undefined;

beforeEach(installAnimations);

afterEach(async () => {
  if (mounted !== undefined) await unmount(mounted);
  mounted = undefined;
  document.body.replaceChildren();
});

function button(label: string): HTMLButtonElement {
  const found = [...document.querySelectorAll('button')].find((element) => element.textContent.trim() === label);
  if (found === undefined) throw new Error(`Missing button ${label}`);
  return found;
}

function immich() {
  const machine = MACHINES.find((place) => place.id === 'm-pop');
  if (machine === undefined) throw new Error('Missing machine');
  const row = placeGroups([{ ...machine, status: 'ready', problem: '', containers: CONTAINERS['m-pop'] ?? [], updates: [] }], { search: '', machine: '', show: 'all', view: 'applications' })[0]?.rows.find((found) => found.name === 'immich');
  if (row === undefined) throw new Error('Missing row');
  return row;
}

async function settle(): Promise<void> {
  for (let i = 0; i < 4; i += 1) await Promise.resolve();
  flushSync();
}

function show(hosting: ReturnType<typeof fakeHosting>, state: Adoption, store = new HostingStore(hosting)): void {
  mounted = mount(AdoptedProject, { target: document.body, props: { store, machineId: 'm-pop', machineName: 'pop-os', row: immich(), adoption: state } });
}

it('K10 6.4.7: Update says what an update does and queues an up with pull only after the confirm step', async () => {
  const hosting = fakeHosting();
  const queue = vi.spyOn(hosting.adopted, 'queue');
  show(hosting, 'adopted');

  button('Update').click();
  await settle();
  for (const sentence of CONFIRM_SENTENCES) expect(document.body.textContent).toContain(sentence);
  expect(queue).not.toHaveBeenCalled();

  button('Update immich').click();
  await settle();
  expect(queue).toHaveBeenCalledWith({ deviceId: 'm-pop', project: 'immich', action: 'UP', pull: true });
  expect(document.querySelector('[role="status"]')?.textContent).toBe('Queued for the machine.');
});

it('H163 retains an in-flight Stop only within this inventory across inspector changes', async () => {
  const hosting = fakeHosting();
  const queue = vi.spyOn(hosting.adopted, 'queue');
  const store = new HostingStore(hosting);
  show(hosting, 'adopted', store);
  button('Stop').click();
  if (mounted) await unmount(mounted);
  show(hosting, 'adopted', store);
  await settle();
  expect(button('Stop').getAttribute('aria-disabled')).toBe('true');
  expect(button('Read status')).toBeTruthy();
  expect(queue).toHaveBeenCalledTimes(1);
  if (mounted) await unmount(mounted);
  show(hosting, 'adopted');
  await settle();
  expect(document.querySelector('[role="status"]')).toBeNull();
});

it('Stop needs no confirm step', async () => {
  const hosting = fakeHosting();
  const queue = vi.spyOn(hosting.adopted, 'queue');
  show(hosting, 'adopted');

  button('Stop').click();
  await settle();
  expect(queue).toHaveBeenCalledWith({ deviceId: 'm-pop', project: 'immich', action: 'STOP', pull: false });
  expect(document.body.textContent).not.toContain(CONFIRM_SENTENCES[1]);
});

it('a not_adopted refusal of a project whose adoption is not known asks for the adoption at the machine', async () => {
  const hosting = fakeHosting();
  vi.spyOn(hosting.adopted, 'queue').mockResolvedValue({ ok: true, value: { id: 'a-1', deviceId: 'm-pop', project: 'immich', action: 'RESTART', pull: false, state: 'refused', reason: 'not_adopted', health: null } });
  show(hosting, 'unknown');
  expect(document.body.textContent).not.toContain('Adopt it at the machine');

  button('Restart').click();
  await settle();
  expect(document.body.textContent).toContain('Adopt it at the machine');
});

it('a project that the machine reports not adopted has no action', () => {
  show(fakeHosting(), 'not-adopted');
  expect(document.querySelectorAll('button')).toHaveLength(0);
  expect(document.body.textContent).toContain('Anima never changes its file.');
});

it('H90 keeps the Stop receipt through refused and mismatched reads and retries the same action without queuing', async () => {
  const hosting = fakeHosting();
  const receipt = { id: 'stop-1', deviceId: 'm-pop', project: 'immich', action: 'STOP' as const, pull: false, state: 'finishing', reason: null, health: null };
  const queue = vi.spyOn(hosting.adopted, 'queue').mockResolvedValue({ ok: true, value: receipt });
  const read = vi.spyOn(hosting.adopted, 'status')
    .mockResolvedValueOnce({ ok: false, error: { code: 'UNAVAILABLE', message: 'The Hub did not answer.' } })
    .mockResolvedValueOnce({ ok: true, value: { ...receipt, deviceId: 'm-nas', state: 'done' } })
    .mockResolvedValueOnce({ ok: true, value: { ...receipt, project: 'elsewhere', state: 'done' } })
    .mockResolvedValueOnce({ ok: true, value: { ...receipt, state: 'done', health: 'not_waited' } });
  show(hosting, 'adopted');
  button('Stop').click();
  await settle();
  expect(document.querySelector('[role="status"]')?.textContent).toBe('Confirming that the stack stopped.');
  button('Read status').click();
  await settle();
  expect(document.querySelector('[role="alert"]')?.textContent).toContain('Read the same receipt again.');
  for (let check = 0; check < 2; check += 1) {
    button('Read status again').click();
    await settle();
    expect(document.querySelector('[role="alert"]')?.textContent).toBe('The Hub returned a different action receipt.');
    expect(document.querySelector('[role="status"]')).toBeNull();
    expect(document.body.textContent).toContain('Last reported stage · finishing');
  }
  button('Read status again').click();
  await settle();
  expect(queue).toHaveBeenCalledTimes(1);
  expect(read.mock.calls).toEqual([['stop-1'], ['stop-1'], ['stop-1'], ['stop-1']]);
  expect(document.querySelector('[role="status"]')?.textContent).toContain('Stopped.');
  expect(document.activeElement).toBe(document.querySelector('[role="status"]'));
});

it('H155 keeps the previous receipt separate when a different action returns no receipt', async () => {
  const hosting = fakeHosting();
  const receipt = { id: 'stop-1', deviceId: 'm-pop', project: 'immich', action: 'STOP' as const, pull: false, state: 'done', reason: null, health: 'not_waited' };
  vi.spyOn(hosting.adopted, 'queue')
    .mockResolvedValueOnce({ ok: true, value: receipt })
    .mockResolvedValueOnce({ ok: false, error: { code: 'UNAVAILABLE', message: 'No receipt returned.' } });
  show(hosting, 'adopted');
  button('Stop').click();
  await settle();
  button('Restart').click();
  await settle();
  expect(document.querySelector('[role="alert"]')?.textContent).toBe('No receipt returned.');
  const prior = document.querySelector('[aria-label="Action receipt"]');
  expect(prior?.textContent).toContain('Previous action · Stop');
  expect(prior?.textContent).toContain('stop-1');
  expect(prior?.textContent).not.toContain('Restart');
});
