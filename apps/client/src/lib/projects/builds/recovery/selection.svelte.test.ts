// @vitest-environment jsdom
import { mount, tick, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { invalidateSession } from '$lib/access/session';
import { fakeHub } from '$lib/devices/hub.fixture';
import { repository } from '../../projects.fixture';
import { sourceBuildApi } from '../api';
import BuildsPanel from '../BuildsPanel.svelte';

const me = { id: crypto.randomUUID() };
const main = repository(crypto.randomUUID(), 'sample/main');
const fork = repository(crypto.randomUUID(), 'sample/fork');
const project = { id: crypto.randomUUID(), repositories: [main, fork] };
const builder = { id: 'workshop', name: 'Workshop', privateCheckout: false, target: 'LINUX_X86_64' };
const commit = 'ab'.repeat(20);
let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  localStorage.clear();
  document.body.replaceChildren();
});

function field(label: string) {
  const control = [...document.querySelectorAll('label')].find((node) => node.textContent?.trim() === label)?.control;
  if (!(control instanceof HTMLSelectElement || control instanceof HTMLInputElement)) throw new Error(label);
  return control;
}

async function set(label: string, value: string) {
  const control = field(label);
  control.value = value;
  control.dispatchEvent(new Event(control instanceof HTMLSelectElement ? 'change' : 'input', { bubbles: true }));
  await tick();
}

function button(label: string) {
  const entry = [...document.querySelectorAll('button')].find((el) => el.textContent.trim() === label);
  if (!entry) throw new Error(label);
  return entry;
}

async function open(placement: unknown = { pinned: null, candidates: [builder] }) {
  const fake = fakeHub({
    Me: { me },
    ProjectBuildPlacement: placement ? { projectBuildPlacement: placement } : undefined,
    QueueProjectSourceBuild: { queueSourceBuild: { id: crypto.randomUUID(), state: 'queued', attempt: 0 } },
  });
  const api = sourceBuildApi(fake.hub);
  app = mount(BuildsPanel, { target: document.body, props: { api, project } });
  button('New build').click();
  await tick();
  await set('Recipe', 'SOURCE_IMAGE');
  await set('Git commit', commit);
  const queues = () => fake.requests.filter(({ operation }) => operation === 'QueueProjectSourceBuild');
  return { api, queues };
}

it('requires another commit selection after a repository change, even when the SHA is shared', async () => {
  const { queues } = await open();
  await set('Repository', fork.id);
  expect(field('Git commit').value).toBe('');
  expect(button('Queue build').disabled).toBe(true);
  await set('Repository', main.id);
  expect(field('Git commit').value).toBe('');
  await set('Repository', fork.id);
  await set('Git commit', commit);
  button('Queue build').click();
  await vi.waitFor(() => expect(queues()).toHaveLength(1));
  expect(queues()[0].variables).toMatchObject({ input: { repository: fork.id, commit } });
});

it.each([
  ['Repository', fork.id], ['Target', 'LINUX_AARCH64'], ['Git commit', 'cd'.repeat(20)],
  ['Build memory (MiB)', '1024'], ['Build method', 'RAILPACK'], ['Recipe', 'DESKTOP_RELEASE'],
  ['Build node', builder.id],
])('sends and saves nothing if %s changes during operator verification', async (label, value) => {
  const { api, queues } = await open();
  const check = api.me;
  const pending = Promise.withResolvers<boolean>();
  api.me = async () => { await pending.promise; return check(); };
  button('Queue build').click();
  await tick();
  await set(label, value);
  pending.resolve(true);
  await vi.waitFor(() => expect(document.body.textContent).toContain('build selection changed'));
  expect(queues()).toHaveLength(0);
  expect(localStorage.length).toBe(0);
});

it.each([{ target: 'LINUX_AARCH64' }, { privateCheckout: true }])('blocks conflicting saved pin evidence %j', async (change) => {
  const { queues } = await open({ pinned: builder, candidates: [{ ...builder, ...change }] });
  expect(document.body.textContent).toContain('saved pin conflicts');
  expect(document.body.textContent).toContain('Target unavailable');
  expect(button('Queue build').disabled).toBe(true);
  document.querySelector('form')?.dispatchEvent(new Event('submit', { cancelable: true }));
  await tick();
  expect(queues()).toHaveLength(0);
});

it('does not offer duplicate node reports as choices', async () => {
  await open({ pinned: builder, candidates: [builder, { ...builder, privateCheckout: true }] });
  expect(document.body.textContent).toContain('Duplicate build nodes');
  expect(button('Queue build').disabled).toBe(true);
});

it('keeps the public queue available with an unknown pin and makes no claim about automatic placement', async () => {
  const { queues } = await open(null);
  expect(document.body.textContent).toContain('Placement unknown');
  expect(document.body.textContent).not.toContain('Automatic placement');
  button('Queue build').click();
  await vi.waitFor(() => expect(queues()).toHaveLength(1));
});

it('retires the source draft on session reset', async () => {
  const { queues } = await open();
  invalidateSession();
  await tick();
  expect(field('Git commit').value).toBe('');
  expect(button('Queue build').disabled).toBe(true);
  expect(queues()).toHaveLength(0);
});

it('shows automatic placement when deselecting an unavailable saved node', async () => {
  await open({ pinned: { ...builder, target: null }, candidates: [] });
  expect(document.querySelector('.choice .selection')?.textContent).toContain('Build support unavailable');
  await set('Build node', '');
  const fieldNode = field('Build node');
  if (!(fieldNode instanceof HTMLSelectElement)) throw new Error('Missing build node');
  expect(fieldNode.selectedOptions[0].textContent).toBe('Automatic placement');
  expect(document.querySelector('.choice .selection')).toBeNull();
  expect(button('Save pin').disabled).toBe(false);
});
