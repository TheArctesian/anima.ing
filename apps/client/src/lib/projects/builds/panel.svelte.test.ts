import { ProjectBuildList } from './list.svelte';
// @vitest-environment jsdom
import { mount, tick, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { repository } from '../projects.fixture';
import { sourceBuildApi } from './api';
import BuildsPanel from './BuildsPanel.svelte';

const repo = '0190a000-0000-7000-8002-000000000002';
const job = '0190a000-0000-7000-8002-000000000003';
const privateRepo = '0190a000-0000-7000-8002-000000000004';
const builder = { id: 'sample-node', name: 'Workshop', target: 'LINUX_AARCH64', privateCheckout: true };
const commit = 'ab'.repeat(20);
const project = { id: 'sample-project', repositories: [
  repository(repo, 'sample/app'),
  repository(privateRepo, 'sample/internal', { private: true }),
] };
let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  localStorage.clear();
  document.body.replaceChildren();
});

function button(label: string): HTMLButtonElement {
  const entry = [...document.querySelectorAll('button')].find((element) =>
    element.textContent?.trim() === label || element.getAttribute('aria-label') === label);
  if (!entry) throw new Error(`Missing button ${label}`);
  return entry;
}

function enter(label: string, value: string): void {
  const field = [...document.querySelectorAll('label')].find((element) => element.textContent?.trim() === label);
  if (!(field?.control instanceof HTMLInputElement)) throw new Error(`Missing input ${label}`);
  field.control.value = value;
  field.control.dispatchEvent(new Event('input', { bubbles: true }));
}

function enterCommit(): void {
  enter('Git commit', commit);
}

function choose(label: string, value: string): void {
  const field = [...document.querySelectorAll('label')].find((element) => element.textContent?.trim() === label);
  if (!(field?.control instanceof HTMLSelectElement)) throw new Error(`Missing select ${label}`);
  field.control.value = value;
  field.control.dispatchEvent(new Event('change', { bubbles: true }));
}

it('recovers the same public build request after a lost reply and shows its accepted job', async () => {
  const answers: Record<string, unknown> = {
    ProjectBuildPlacement: { projectBuildPlacement: { pinned: null, candidates: [] } },
  };
  const fake = fakeHub(answers);
  const api = sourceBuildApi(fake.hub);
  const open = () => mount(BuildsPanel, { target: document.body, props: { api, project } });
  const mutations = () => fake.requests.filter(({ operation }) => operation === 'QueueProjectSourceBuild');
  app = open();

  button('New build').click();
  await tick();
  choose('Recipe', 'SOURCE_IMAGE');
  await tick();
  enterCommit();
  await tick();
  await vi.waitFor(() => expect(button('Queue build').disabled).toBe(false));
  button('Queue build').click();
  await vi.waitFor(() => expect(button('Recover build request').getAttribute('aria-busy')).toBeNull());
  const original = mutations()[0]?.variables;
  expect(original).toMatchObject({ input: {
    repository: repo, commit, target: 'LINUX_X86_64', strategy: 'AUTO', memoryMib: 2048,
  } });
  expect(mutations()).toHaveLength(1);

  await unmount(app);
  app = open();
  await tick();
  expect(mutations()).toHaveLength(1);
  answers['QueueProjectSourceBuild'] = { queueSourceBuild: { id: job, state: 'queued', attempt: 0 } };
  button('Recover build request').click();
  await vi.waitFor(() => expect(document.body.textContent).toContain(job));
  expect(mutations()).toHaveLength(2);
  expect(mutations()[1]?.variables).toEqual(original);

  answers['ProjectSourceBuildStatus'] = { sourceBuild: { id: job, state: 'done', attempt: 1 } };
  button('Refresh builds').click();
  await vi.waitFor(() => expect(document.body.textContent).toContain('Image ready'));
  expect(fake.requests.map(({ operation }) => operation).filter((operation) => !['ProjectBuildPlacement', 'ProjectBuildList'].includes(operation))).toEqual([
    'QueueProjectSourceBuild', 'QueueProjectSourceBuild', 'ProjectSourceBuildStatus',
  ]);
});

it('queues a private repository only after saving a capable node pin and uses its architecture', async () => {
  const fake = fakeHub({
    ProjectBuildPlacement: { projectBuildPlacement: { pinned: null, candidates: [builder] } },
    SetProjectBuildPin: { setProjectBuildPin: { pinned: builder, candidates: [builder] } },
    QueueProjectSourceBuild: { queueSourceBuild: { id: job, state: 'queued', attempt: 0 } },
    ProjectSourceBuildStatus: { sourceBuild: { id: job, state: 'failed', attempt: 1, reason: 'limit_memory' } },
  });
  app = mount(BuildsPanel, { target: document.body, props: { api: sourceBuildApi(fake.hub), project } });
  button('New build').click();
  await tick();
  expect(document.body.textContent).not.toContain('Workshop');
  choose('Recipe', 'SOURCE_IMAGE');
  await vi.waitFor(() => expect(document.body.textContent).toContain('Workshop'));
  choose('Repository', privateRepo);
  enterCommit();
  await tick();
  expect(button('Queue build').disabled).toBe(true);

  choose('Build node', builder.id);
  await tick();
  expect(button('Queue build').disabled).toBe(true);
  button('Save pin').click();
  await vi.waitFor(() => expect(button('Queue build').disabled).toBe(false));
  button('Queue build').click();
  await vi.waitFor(() => expect(document.body.textContent).toContain(job));
  expect(fake.requests.find(({ operation }) => operation === 'SetProjectBuildPin')?.variables).toEqual({
    project: project.id, device: builder.id,
  });
  expect(fake.requests.find(({ operation }) => operation === 'QueueProjectSourceBuild')?.variables).toMatchObject({
    input: { repository: privateRepo, target: 'LINUX_AARCH64', commit },
  });
  button('Refresh builds').click();
  await vi.waitFor(() => expect(document.body.textContent).toContain('The build ran out of memory.'));
});

const desktopJob = {
  id: job, type: 'build', state: 'QUEUED', attempt: 0, deviceId: null, placement: 'No Mac that takes native jobs asked for work',
  reason: null, createdAt: '2026-12-06T10:00:00Z',
  build: { recipe: 'desktop_release', commit, target: 'darwin-universal', version: '0.9.0' },
};

it('queues a desktop build of a public repository with its version and lists the builds of the project from the hub', async () => {
  const answers: Record<string, unknown> = {
    ProjectBuildPlacement: { projectBuildPlacement: { pinned: null, candidates: [] } },
    ProjectBuildList: { jobs: { nodes: [] } },
  };
  const fake = fakeHub(answers);
  app = mount(BuildsPanel, { target: document.body, props: { api: sourceBuildApi(fake.hub), project } });
  await vi.waitFor(() => expect(document.body.textContent).toContain('Queued builds and their logs will appear here.'));
  button('New build').click();
  await tick();
  choose('Repository', privateRepo);
  enterCommit();
  enter('Version', '0.9.0');
  await tick();
  expect(document.body.textContent).toContain('A desktop build needs a public repository.');
  expect(button('Queue build').disabled).toBe(true);

  choose('Repository', repo);
  choose('Target', 'DARWIN_UNIVERSAL');
  enter('Version', '0.9');
  await tick();
  expect(button('Queue build').disabled).toBe(true);
  enter('Version', '0.9.0');
  await tick();
  answers['QueueProjectDesktopBuild'] = { queueProjectBuild: desktopJob };
  answers['ProjectBuildList'] = { jobs: { nodes: [desktopJob] } };
  button('Queue build').click();
  await vi.waitFor(() => expect(document.body.textContent).toContain('No Mac that takes native jobs asked for work'));
  const sent = fake.requests.find(({ operation }) => operation === 'QueueProjectDesktopBuild')?.variables;
  expect(sent).toMatchObject({ input: {
    repository: repo, recipe: 'DESKTOP_RELEASE', commit, target: 'DARWIN_UNIVERSAL', version: '0.9.0',
  } });
  expect(document.body.textContent).toContain('macOS universal');
  expect(document.querySelector('[aria-label="Recent requests on this device"]')).toBeNull();

  answers['ProjectBuildLog'] = { job: { job: { id: job, projectId: project.id, type: 'build', attempt: 0 }, log: 'step checkout: done' } };
  const row = [...document.querySelectorAll('button[aria-expanded]')].find((element) => element.textContent?.includes('Desktop build'));
  if (!(row instanceof HTMLButtonElement)) throw new Error('Missing build row');
  row.click();
  await vi.waitFor(() => expect(document.querySelector('pre')?.textContent).toBe('step checkout: done'));
});

it('sends the same desktop request ID again after a lost reply', async () => {
  const answers: Record<string, unknown> = {
    ProjectBuildPlacement: { projectBuildPlacement: { pinned: null, candidates: [] } },
    ProjectBuildList: { jobs: { nodes: [] } },
  };
  const fake = fakeHub(answers);
  app = mount(BuildsPanel, { target: document.body, props: { api: sourceBuildApi(fake.hub), project } });
  button('New build').click();
  await tick();
  enterCommit();
  enter('Version', '0.9.0');
  await tick();
  button('Queue build').click();
  await vi.waitFor(() => expect(document.body.textContent).toContain('The hub did not confirm the build.'));
  answers['QueueProjectDesktopBuild'] = { queueProjectBuild: desktopJob };
  button('Recover build request').click();
  await vi.waitFor(() => expect(document.body.textContent).not.toContain('Recover build request'));
  const sends = fake.requests.filter(({ operation }) => operation === 'QueueProjectDesktopBuild').map(({ variables }) => variables);
  expect(sends).toHaveLength(2);
  expect(sends[1]).toEqual(sends[0]);
});

it('distinguishes unknown placement, saved pins and unsaved choices without changing a pin', async () => {
  const answers: Record<string, unknown> = {};
  const fake = fakeHub(answers);
  app = mount(BuildsPanel, { target: document.body, props: { api: sourceBuildApi(fake.hub), project } });
  await vi.waitFor(() => expect(document.body.textContent).toContain('The hub did not answer'));
  expect(document.querySelector('select')?.selectedOptions[0]?.textContent).toBe('Placement unavailable');
  expect(document.body.textContent).not.toContain('Automatic placement');
  expect(button('Save pin').disabled).toBe(true);

  answers.ProjectBuildPlacement = { projectBuildPlacement: { pinned: null, candidates: [builder] } };
  button('Refresh build nodes').click();
  await vi.waitFor(() => expect(document.body.textContent).toContain('Automatic placement'));
  expect(document.body.textContent).toContain('Source images only');
  choose('Build node', builder.id);
  await tick();
  expect(document.body.textContent).toContain('Save this selection');

  answers.ProjectBuildPlacement = { projectBuildPlacement: { pinned: builder, candidates: [builder] } };
  button('Refresh build nodes').click();
  await vi.waitFor(() => expect(button('Save pin').disabled).toBe(true));
  delete answers.ProjectBuildPlacement;
  button('Refresh build nodes').click();
  await vi.waitFor(() => expect(document.body.textContent).toContain('Last known settings shown'));
  button('New build').click();
  await tick();
  choose('Recipe', 'SOURCE_IMAGE');
  await tick();
  enterCommit();
  await tick();
  expect(button('Queue build').disabled).toBe(true);
  expect(document.body.textContent).toContain('Refresh build nodes to check target support');
  answers.ProjectBuildPlacement = { projectBuildPlacement: { pinned: builder, candidates: [builder] } };
  button('Refresh build nodes').click();
  await vi.waitFor(() => expect(button('Queue build').disabled).toBe(false));
  expect(fake.requests.some(({ operation }) => operation === 'SetProjectBuildPin')).toBe(false);
});

it('explains automatic detection only when a source image uses it', async () => {
  const fake = fakeHub({ ProjectBuildPlacement: { projectBuildPlacement: { pinned: null, candidates: [] } } });
  app = mount(BuildsPanel, { target: document.body, props: { api: sourceBuildApi(fake.hub), project } });
  button('New build').click();
  await tick();
  const hint = 'Otherwise tries Railpack';
  expect(document.body.textContent).not.toContain(hint);
  choose('Recipe', 'SOURCE_IMAGE');
  await tick();
  expect(document.body.textContent).toContain(hint);
  choose('Build method', 'DOCKERFILE');
  await tick();
  expect(document.body.textContent).not.toContain(hint);
});

it('keeps an unconfirmed selection distinct from a saved pin after a lost reply', async () => {
  const fake = fakeHub({ ProjectBuildPlacement: { projectBuildPlacement: { pinned: null, candidates: [builder] } } });
  app = mount(BuildsPanel, { target: document.body, props: { api: sourceBuildApi(fake.hub), project } });
  await vi.waitFor(() => expect(document.body.textContent).toContain('Automatic placement'));
  choose('Build node', builder.id);
  await tick();
  button('Save pin').click();
  await vi.waitFor(() => expect(document.body.textContent).toContain('Selection unconfirmed'));
  expect(document.body.textContent).not.toContain('Last known settings shown');
  expect(fake.requests.filter(({ operation }) => operation === 'SetProjectBuildPin')).toHaveLength(1);
});

it('WS-09 searches older project jobs for this exact repository and commit',async () => {
  const api = sourceBuildApi(fakeHub().hub);
  const listing = vi.spyOn(api,'list');
  const row = {...desktopJob,claimedAt:null,endedAt:null,state:'QUEUED' as const,projectId:project.id,repository:'sample/app'};
  listing.mockResolvedValueOnce({ok:true,value:{jobs:{nodes:[],pageInfo:{hasNextPage:true,endCursor:'older'}}}});
  listing.mockResolvedValueOnce({ok:true,value:{jobs:{nodes:[row,{...row,id:'other',repository:'wrong'}],
    pageInfo:{hasNextPage:false,endCursor:null}}}});
  const list = new ProjectBuildList(api,project.id,{fullName:'sample/app',sha:commit});
  await list.refresh();
  expect(listing).toHaveBeenLastCalledWith(project.id,'older');
  expect(list.builds.map(item=>item.id)).toEqual([job]);
});

it('updates target guidance without changing the pin, target or queue', async () => {
  const nodes = { pinned: null, candidates: [builder] };
  const fake = fakeHub({ ProjectBuildPlacement: { projectBuildPlacement: nodes } });
  app = mount(BuildsPanel, { target: document.body, props: { api: sourceBuildApi(fake.hub), project } });
  button('New build').click();
  await tick();
  choose('Recipe', 'SOURCE_IMAGE');
  await vi.waitFor(() => expect(document.body.textContent).toContain('Check whether your app supports Linux ARM64'));
  choose('Target', 'LINUX_AARCH64');
  await tick();
  expect(document.body.textContent).toContain('1 node reported support');
  choose('Repository', privateRepo);
  await tick();
  expect(document.body.textContent).not.toContain('1 node reported support');
  expect(document.body.textContent).toContain('node you pin for private checkout');
  choose('Build node', builder.id);
  await tick();
  expect(document.body.textContent).toContain('Save the build node selection to check its target');
  expect(fake.requests.some(({ operation }) => ['SetProjectBuildPin', 'QueueProjectSourceBuild'].includes(operation))).toBe(false);
});
it('separates the requested commit and the job log, discarding stale or mismatched attempts', async () => {
  const build = { ...desktopJob, state: 'DONE', attempt: 1, endedAt: '2026-12-06T10:05:00Z',
    build: { recipe: 'source_image_v1', target: 'linux-aarch64', commit } };
  const answers: Record<string, unknown> = { ProjectBuildList: { jobs: { nodes: [build] } } };
  const fake = fakeHub(answers);
  const api = sourceBuildApi(fake.hub);
  const late = Promise.withResolvers<Awaited<ReturnType<typeof api.log>>>();
  vi.spyOn(api, 'log').mockReturnValueOnce(late.promise);
  app = mount(BuildsPanel, { target: document.body, props: { api, project } });
  const row = await vi.waitFor(() => {
    const found = document.querySelector<HTMLButtonElement>('button.row');
    if (!found) throw new Error('Expected build history');
    return found;
  });
  row.click();
  await tick();
  expect(document.body.textContent).toContain('Attempt 1');
  expect(document.body.textContent).toContain(commit);
  expect(document.body.textContent).toContain('source verification');
  expect(document.querySelector('time[datetime="2026-12-06T10:05:00Z"]')).not.toBeNull();
  answers.ProjectBuildList = { jobs: { nodes: [{ ...build, attempt: 2 }] } };
  button('Refresh builds').click();
  await vi.waitFor(() => expect(row.getAttribute('aria-expanded')).toBe('false'));
  const old = { id: job, attempt: 1, projectId: project.id, type: 'build' };
  answers.ProjectBuildLog = { job: { job: old, log: 'old' } };
  row.click();
  await vi.waitFor(() => expect(document.body.textContent).toContain('Could not confirm'));
  answers.ProjectBuildLog = { job: { job: { ...old, attempt: 2 }, log: 'current' } };
  button('Refresh job log').click();
  await vi.waitFor(() => expect(document.querySelector('pre')?.textContent).toBe('current'));
  late.resolve({ ok: true, value: { job: { job: old, log: 'stale' } } });
  await tick();
  expect(document.querySelector('pre')?.textContent).toBe('current');
  expect(document.body.textContent).toContain('May include earlier attempts');
});
