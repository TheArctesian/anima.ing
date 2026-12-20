// @vitest-environment jsdom
import { APPLY_PROGRESS, container } from '$lib/containers/containers.fixture';
import type { Container } from '$lib/containers/api';
import inventory from '../../../../../crates/anima-cli/tests/it/containers/applications.json';
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import { fakeHosting, type FakeHosting } from './hosting.fixture';
import HostingList from './HostingList.svelte';
import { HostingStore } from './store.svelte';

let app: ReturnType<typeof mount> | undefined;
let calls: FakeHosting;

beforeEach(() => {
  installAnimations();
  calls = fakeHosting();
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
  vi.useRealTimers();
});

async function open(hosting = calls): Promise<HostingStore> {
  const store = new HostingStore(hosting);
  app = mount(HostingList, { target: document.body, props: { store } });
  await store.load();
  flushSync();
  return store;
}

const text = (selector: string) => [...document.querySelectorAll(selector)].map((each) => each.textContent.replace(/\s+/g, ' ').trim());

it('HSE-002: reads the containers of each machine and shows one group for each with the status of the machine, and Nothing installed with the catalogue for an empty one', async () => {
  await open();
  expect(calls.containersAsked.toSorted()).toEqual(['m-mini', 'm-nas', 'm-pop']);
  expect(text('tr.group th')).toEqual(['mini · Nothing installed Down Install from the catalogue', 'nas · 1 item Up 0 of 1 running', 'pop-os · 2 items Up 3 of 3 running']);
  expect(text('tbody th[scope="row"]')).toEqual(['S samba Not managed example/samba', '▸ immich Not managed Compose project · 2 containers', 'watchtower Not managed containrrr/watchtower']);
});

it('HSE-002: an application opens to its containers', async () => {
  await open();
  const toggle = document.querySelector<HTMLButtonElement>('button.open');
  expect(toggle?.getAttribute('aria-expanded')).toBe('false');
  toggle?.click();
  flushSync();
  expect(toggle?.getAttribute('aria-expanded')).toBe('true');
  expect(text('tr.inner:not(.started) th')).toEqual(['immich-redis Container of immich', 'immich-server Container of immich']);
});

it('HSE-002: the field finds a container on any machine and hides the machines with no match', async () => {
  const store = await open();
  store.search = 'watch';
  flushSync();
  expect(text('tr.group th')).toEqual(['pop-os · 1 item Up 3 of 3 running']);
});

it('HSE-002: a machine that does not answer keeps its group with the words of the hub, and the others still show', async () => {
  calls.failing['m-nas'] = 'Docker was not read: the device has no SSH credential in Anima.';
  await open();
  expect(text('tr.group th')[1]).toBe('nas Up Docker was not read: the device has no SSH credential in Anima.');
  expect(text('tbody th[scope="row"]')).toHaveLength(2);
});

it('HOST-021: looks for newer images only when the operator asks, on each machine that answered', async () => {
  calls.failing['m-nas'] = 'No Docker.';
  const store = await open();
  expect(calls.updatesAsked).toEqual([]);
  await store.checkUpdates();
  expect(calls.updatesAsked.toSorted()).toEqual(['m-mini', 'm-pop']);
});

it('HOST-001 HOST-017: a container on any machine opens its log or its details below the list, read from its machine', async () => {
  await open();
  const press = (label: string) => [...document.querySelectorAll<HTMLButtonElement>('button')].find((each) => each.getAttribute('aria-label') === label)?.click();
  press('Log of watchtower');
  await Promise.resolve();
  await Promise.resolve();
  flushSync();
  expect(calls.logMachines).toEqual(['m-pop']);
  expect(calls.logs.logsAsked).toEqual([['c'.repeat(64), 200]]);
  expect(document.querySelector('.log h3')?.textContent).toBe('Log of watchtower');
  press('Details of samba');
  await Promise.resolve();
  await Promise.resolve();
  flushSync();
  expect(calls.logMachines).toEqual(['m-pop', 'm-nas']);
  expect(document.querySelector('.log')).toBeNull();
  expect(document.querySelector('.detail h3')?.textContent).toBe('Details of samba');
});

it('HOST-034: the choice Containers lists each container of each machine, and a machine that did not answer stays with its reason', async () => {
  calls.failing['m-nas'] = 'The device has no SSH credential.';
  const store = await open();
  store.view = 'containers';
  flushSync();
  expect(text('tbody th[scope="row"]')).toEqual(['immich-redis Not managed example/tracks:0.36 · Container of immich', 'immich-server Not managed example/tracks:0.36 · Container of immich', 'watchtower Not managed containrrr/watchtower']);
  expect(text('tr.group th')).toContain('nas Up The device has no SSH credential.');
  expect(document.querySelectorAll('button[aria-label^="Log of"]')).toHaveLength(3);
});

it('HOST-030: an open project says the folder and the files that Compose started it from, as Docker says', async () => {
  const store = await open();
  store.toggle('m-pop/project/immich');
  flushSync();
  expect(text('tr.started th')).toEqual(['Selection ID project:immich Started by Compose in /srv/immich from /srv/immich/compose.yaml, /srv/immich/compose.override.yaml']);
  store.view = 'containers';
  flushSync();
  expect(document.querySelector('tr.started')).toBeNull();
});

it('HSE-022: Install from the catalogue of a machine with nothing installed asks for the picker with that machine', async () => {
  const asked: string[] = [];
  const store = new HostingStore(calls);
  app = mount(HostingList, { target: document.body, props: { store, oninstall: (id: string) => asked.push(id) } });
  await store.load();
  flushSync();
  [...document.querySelectorAll<HTMLButtonElement>('tr.group button')].find((each) => each.textContent === 'Install from the catalogue')?.click();
  expect(asked).toEqual(['m-mini']);
});

function actionButton(label: string): HTMLButtonElement | undefined {
  return [...document.querySelectorAll<HTMLButtonElement>('button')].find((button) =>
    button.getAttribute('aria-label') === label || button.textContent?.trim() === label);
}

function confirmRestart(): void {
  actionButton('Actions for watchtower')?.click();
  flushSync();
  expect(document.querySelector('[role="dialog"]')?.textContent).toContain('watchtower on pop-os');
  const action = document.querySelector<HTMLSelectElement>('[role="dialog"] select');
  if (action === null) throw new Error('The action selector did not open.');
  action.value = 'RESTART';
  action.dispatchEvent(new Event('change', { bubbles: true }));
  flushSync();
  actionButton('Queue restart')?.click();
}

it('H81 keeps exact action completion separate from newly observed health', async () => {
  const queue = vi.fn(calls.actions.queue);
  const status = vi.fn(calls.actions.status);
  let afterAction = false;
  await open({
    ...calls,
    containers: async (device) => {
      const result = await calls.containers(device);
      if (!result.ok || device !== 'm-pop') return result;
      return { ok: true, value: result.value.map((item) => ({ ...item, actionsAvailable: true,
        ...(afterAction && item.id === 'c'.repeat(64) ? { health: 'UNHEALTHY' as const, status: 'Up 1 second (unhealthy)' } : {}),
      })) };
    },
    actions: { queue, status },
  });
  vi.useFakeTimers();
  expect(actionButton('Actions for samba')).toBeUndefined();
  confirmRestart();
  flushSync();
  expect(document.querySelector<HTMLSelectElement>('[role="dialog"] select')?.disabled).toBe(true);
  await Promise.resolve();
  flushSync();
  expect(queue).toHaveBeenCalledExactlyOnceWith('m-pop', 'c'.repeat(64), 'RESTART');
  expect(document.querySelector('[role="status"]')?.textContent).toContain('Queued');
  expect(calls.containersAsked.filter((id) => id === 'm-pop')).toHaveLength(1);

  afterAction = true;
  await vi.advanceTimersByTimeAsync(2500);
  flushSync();
  expect(status).toHaveBeenCalledExactlyOnceWith('action-1');
  expect(document.querySelector('[role="status"]')?.textContent).toContain('Completed.');
  expect(document.querySelector('[aria-label="Current container health"]')?.textContent).toContain('Unhealthy');
  expect(calls.containersAsked.filter((id) => id === 'm-pop')).toHaveLength(2);
});

it('H81 retains the receipt through a refused health read and an absent exact container', async () => {
  const queue = vi.fn(calls.actions.queue);
  const status = vi.fn(calls.actions.status).mockResolvedValue({ ok: true, value: { id: 'action-1', state: 'failed', reason: 'protected' } });
  let afterAction = false;
  await open({
    ...calls,
    containers: async (device) => {
      const result = await calls.containers(device);
      if (!result.ok || device !== 'm-pop') return result;
      return { ok: true, value: afterAction ? [] : result.value.map((item) => ({ ...item, actionsAvailable: true })) };
    },
    actions: { queue, status },
  });
  vi.useFakeTimers();
  confirmRestart();
  await Promise.resolve();
  calls.failing['m-pop'] = 'The device could not be reached.';
  afterAction = true;
  await vi.advanceTimersByTimeAsync(2500);
  flushSync();
  const dialog = document.querySelector('[role="dialog"]');
  expect(dialog?.textContent).toContain('action-1');
  expect(dialog?.textContent).toContain('This container is protected');
  expect(dialog?.querySelector('[role="alert"]')?.textContent).toContain('The device could not be reached.');

  delete calls.failing['m-pop'];
  const retry = actionButton('Read health again');
  retry?.click();
  retry?.click();
  flushSync();
  expect(retry?.getAttribute('aria-busy')).toBe('true');
  expect(calls.containersAsked.filter((id) => id === 'm-pop')).toHaveLength(3);
  await vi.advanceTimersByTimeAsync(0);
  flushSync();
  expect(dialog?.textContent).toContain('The device no longer lists this container ID.');
  expect(queue).toHaveBeenCalledTimes(1);
  expect(status).toHaveBeenCalledTimes(1);
  actionButton('Close')?.click();
  await vi.advanceTimersByTimeAsync(500);
  flushSync();
  expect(document.activeElement).toBe(document.querySelector('table'));
});

it('H78 opens the managed selection without taking unrelated members of the same Compose project', async () => {
  const members = inventory.containers.map((member) => container({
    ...member,
    state: member.state as Container['state'],
    health: member.health as Container['health'],
    composeProjectState: member.composeProjectState as Container['composeProjectState'],
  }));
  calls.failing['m-nas'] = 'Docker refused the read.';
  const store = await open({
    ...calls,
    containers: (device) => device === 'm-pop'
      ? Promise.resolve({ ok: true, value: members })
      : calls.containers(device),
  });
  const find = (id: string) => document.querySelector(`tr[data-selection-id="${id}"]`);
  const managed = find(inventory.managed);
  expect(managed?.textContent).toContain('2 containers');
  expect(managed?.textContent).toContain('Partly running');
  expect(managed?.textContent).toContain('1 of 2 running');
  expect(managed?.textContent).not.toContain('Remove');
  expect(find(inventory.other)?.textContent).toContain('Failing');
  expect(find('project:mosaic')?.textContent).toContain('Paused');
  expect(find(`container:${members[3]?.id ?? ''}`)?.textContent).toContain('Created');

  const button = managed?.querySelector<HTMLButtonElement>('button.open');
  if (button === undefined || button === null) throw new Error('the managed application can open');
  button.click();
  flushSync();
  expect(button.getAttribute('aria-expanded')).toBe('true');
  expect(text('tr.started th')[0]).toContain(inventory.managed);
  expect(text('tr.inner:not(.started) th')).toEqual(['mosaic-db Container of mosaic', 'mosaic-web Container of mosaic']);

  store.search = 'DB';
  flushSync();
  expect(find(inventory.managed)).not.toBeNull();
  expect(find(inventory.other)).toBeNull();
  expect(document.body.textContent).toContain('Docker refused the read.');
  store.show = 'not-managed';
  flushSync();
  expect(find(inventory.managed)).toBeNull();
});

it('HSE-025: a queued install is a row at the top of its machine group until the machine reports the application', async () => {
  vi.useFakeTimers({ now: Date.parse(APPLY_PROGRESS.queuedAt) });
  const base = { id: 'apply-1', deviceId: 'm-nas', applicationId: 'app-1', reason: null, health: 'healthy', ...APPLY_PROGRESS };
  const statuses = [{ ...base, id: 'other-apply', state: 'done' }, { ...base, state: 'running' }, { ...base, state: 'done' }];
  const status = vi.fn(async () => ({ ok: true as const, value: statuses.shift() ?? null }));
  const hosting: FakeHosting = { ...calls, apply: { ...calls.apply, status } };
  const store = await open(hosting);
  store.follow({ id: 'apply-1', deviceId: 'm-nas', applicationId: 'app-1', state: 'queued', reason: null, health: null, ...APPLY_PROGRESS }, 'tracks');
  flushSync();
  expect(text('tr.install > *').filter(Boolean)).toEqual(['tracks Install from Anima', 'Waiting… 0 s', 'Log']);
  await vi.advanceTimersByTimeAsync(2500);
  flushSync();
  expect(text('tr.install > *').filter(Boolean)).toEqual(['tracks Install from Anima', 'Waiting… 2 s', 'Log']);
  await vi.advanceTimersByTimeAsync(2500);
  flushSync();
  expect(text('tr.install > *').filter(Boolean)).toEqual(['tracks Install from Anima', 'Pulling… 5 s', 'Log']);
  await vi.advanceTimersByTimeAsync(2500);
  flushSync();
  expect(text('tr.install > *').filter(Boolean)).toEqual(['tracks Install from Anima', 'Starting… 7 s', 'Log']);
  expect(hosting.containersAsked.filter((id) => id === 'm-nas')).toHaveLength(2);
  store.dismiss('apply-1');
  flushSync();
  expect(text('tr.install > *').filter(Boolean)).toEqual([]);
});

it('R-825: an install that the hub holds is a row after a reload, and Log shows its step lines', async () => {
  vi.useFakeTimers({ now: Date.parse('2026-12-20T10:01:05Z') });
  const running = { id: 'apply-9', deviceId: 'm-pop', applicationId: 'abcdef12-0000', state: 'running', reason: null, health: null, ...APPLY_PROGRESS, step: 'pull_and_start' };
  const hosting: FakeHosting = { ...calls, apply: { ...calls.apply, applies: (id) => Promise.resolve({ ok: true, value: id === 'm-pop' ? [running] : [] }), status: () => Promise.resolve({ ok: true, value: running }) } };
  const store = await open(hosting);
  expect(text('tr.install > *').filter(Boolean)).toEqual(['Install abcdef12 Install from Anima', 'Pulling… 1 min 5 s', 'Log']);
  await store.toggleLog('apply-9');
  flushSync();
  expect(document.querySelector('tr.install-log pre')?.textContent).toBe('application_apply step=fetch_files\napplication_apply step=stage\n');
  store.stopFollowing();
});
