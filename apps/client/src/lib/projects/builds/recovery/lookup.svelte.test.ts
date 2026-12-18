// @vitest-environment jsdom
import { mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { repository } from '../../projects.fixture';
import { sourceBuildApi } from '../api';
import { SourceBuilds } from '../builds.svelte';
import BuildsPanel from '../BuildsPanel.svelte';

const operator = crypto.randomUUID();
const me = { id: operator };
const selection = {
  repository: crypto.randomUUID(), commit: 'ab'.repeat(20),
  target: 'LINUX_X86_64', strategy: 'AUTO', memoryMib: 2048,
} as const;
const project = { id: crypto.randomUUID(), repositories: [repository(selection.repository, 'sample/app')] };
const job = { id: crypto.randomUUID(), state: 'queued', attempt: 0 };
const pending = { input: { ...selection, request: crypto.randomUUID() }, job: null };
const saved = JSON.stringify([pending]);
let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  vi.restoreAllMocks();
  if (app) await unmount(app);
  app = undefined;
  localStorage.clear();
  document.body.replaceChildren();
});

function fixture() {
  const answers: Record<string, unknown> = {
    Me: { me }, ProjectBuildList: { jobs: { nodes: [] } }, ProjectSourceBuildRecovery: { me, sourceBuildRecovery: job },
  };
  const fake = fakeHub(answers);
  const api = sourceBuildApi(fake.hub);
  const key = `anima-source-builds:v2:${api.origin}:${operator}:${project.id}`;
  const current = new Set<string>([selection.repository]);
  const builds = new SourceBuilds(api, localStorage, project.id, (repo) => current.has(repo));
  const writes = () => fake.requests.filter(({ operation }) => operation === 'QueueProjectSourceBuild');
  localStorage.setItem(key, saved);
  return { answers, api, key, builds, current, fake, writes };
}

function button(label: string) {
  const found = [...document.querySelectorAll('button')].find((node) => node.textContent?.trim() === label);
  if (!found) throw new Error(`Missing ${label}`);
  return found;
}

it('never adopts legacy records or requests from other projects, operators or Hubs', async () => {
  const { api, key, builds, fake } = fixture();
  localStorage.removeItem(key);
  for (const other of [key.replace(project.id, crypto.randomUUID()), key.replace(operator, crypto.randomUUID()),
    key.replace(api.origin, 'https://other.test'), `anima-source-builds:${api.origin}:${project.id}`]) {
    localStorage.setItem(other, saved);
  }
  await builds.restore();
  expect(builds.requests).toEqual([]);
  expect(fake.requests.map(({ operation }) => operation)).toEqual(['Me']);
});

it('reads no local inputs without identity and sends none on operator change', async () => {
  const { answers, builds, fake } = fixture();
  const read = vi.spyOn(Storage.prototype, 'getItem');
  answers['Me'] = undefined;
  expect(await builds.restore()).toBe(false);
  expect(read).not.toHaveBeenCalled();
  answers['Me'] = { me };
  await builds.restore();
  answers['Me'] = { me: { id: crypto.randomUUID() } };
  expect(await builds.recover(builds.requests[0])).toBe(false);
  expect(builds.requests).toEqual([]);
  expect(fake.requests.map(({ operation }) => operation)).toEqual(['Me', 'Me', 'Me']);
});

it.each(['operator', 'repository', 'session'])('drops a lookup when the %s changes during recovery', async (change) => {
  const { answers, api, key, builds, current, writes } = fixture();
  await builds.restore();
  const recover = api.recover;
  api.recover = (input) => {
    if (change === 'operator') answers['ProjectSourceBuildRecovery'] = { me: { id: crypto.randomUUID() }, sourceBuildRecovery: job };
    if (change === 'repository') current.clear();
    if (change === 'session') builds.clear();
    return recover(input);
  };
  expect(await builds.recover(builds.requests[0])).toBe(false);
  expect(builds.requests).toEqual([]);
  expect(localStorage.getItem(key)).toBe(saved);
  expect(writes()).toEqual([]);
});

it('preserves temporarily unavailable repository requests and refuses to evict unresolved history', async () => {
  const { key, builds, writes } = fixture();
  const hidden = Array.from({ length: 12 }, () => ({
    input: { ...selection, request: crypto.randomUUID(), repository: crypto.randomUUID() }, job: null,
  }));
  localStorage.setItem(key, JSON.stringify(hidden));
  await builds.start(selection, () => true);
  expect(writes()).toEqual([]);
  expect(localStorage.getItem(key)).toBe(JSON.stringify(hidden));
  localStorage.setItem(key, JSON.stringify(hidden.slice(1)));
  await builds.start(selection, () => true);
  expect(writes()).toHaveLength(1);
  expect(JSON.parse(localStorage.getItem(key) ?? '[]')).toEqual(expect.arrayContaining(hidden.slice(1)));
});

it('shows the exact recovered job even when the Hub first page is empty', async () => {
  const { api, writes } = fixture();
  app = mount(BuildsPanel, { target: document.body, props: { api, project } });
  await vi.waitFor(() => expect(button('Recover build request')).toBeDefined());
  button('Recover build request').click();
  await vi.waitFor(() => expect(document.body.textContent).toContain(job.id));
  expect(writes()).toEqual([]);
});

it.each([null, undefined, { ...job, attempt: -1 }])('keeps missing or unsupported recovery local until explicitly forgotten', async (reply) => {
  const { api, answers, key, writes } = fixture();
  answers['ProjectSourceBuildRecovery'] = reply === undefined ? undefined : { me, sourceBuildRecovery: reply };
  app = mount(BuildsPanel, { target: document.body, props: { api, project } });
  await vi.waitFor(() => expect(button('Recover build request')).toBeDefined());
  button('Recover build request').click();
  await vi.waitFor(() => expect(button('Forget local request')).toBeDefined());
  expect(document.body.textContent).toContain('does not cancel');
  vi.spyOn(Storage.prototype, 'setItem').mockImplementationOnce(() => { throw new Error('storage denied'); });
  button('Forget local request').click();
  await vi.waitFor(() => expect(document.body.textContent).toContain('could not be removed'));
  expect(localStorage.getItem(key)).toBe(saved);
  expect(button('New build').disabled).toBe(true);
  button('Forget local request').click();
  await vi.waitFor(() => expect(button('New build').disabled).toBe(false));
  expect(writes()).toEqual([]);
});
