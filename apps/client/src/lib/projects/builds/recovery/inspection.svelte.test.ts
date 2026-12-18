// @vitest-environment jsdom
import { mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { sourceBuildApi } from '../api';
import { ProjectBuildList } from '../list.svelte';
import ProjectBuildListView from '../ProjectBuildList.svelte';

const id = crypto.randomUUID();
const projectId = crypto.randomUUID();
const job = { id, projectId, attempt: 1, type: 'build', state: 'DONE', createdAt: '2026-12-17T12:30:00Z',
  build: { recipe: 'source_image_v1', target: 'linux-x86_64', commit: 'ab'.repeat(20) } };
let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

async function open(change: Record<string, unknown> = {}) {
  const current = { ...job, ...change };
  const fake = fakeHub({
    ProjectBuildList: { jobs: { nodes: [current] } },
    ProjectBuildLog: { job: { job: { ...current, projectId }, log: '' } },
  });
  const list = new ProjectBuildList(sourceBuildApi(fake.hub), projectId);
  await list.refresh();
  app = mount(ProjectBuildListView, { target: document.body, props: { list } });
  await list.toggle(current.id);
  return fake;
}

it('copies only a read-only inspection for the exact completed source attempt', async () => {
  const writeText = vi.fn().mockResolvedValue(undefined);
  vi.stubGlobal('navigator', { clipboard: { writeText } });
  const fake = await open();
  const copy = [...document.querySelectorAll('button')].find((el) => el.textContent.trim() === 'Copy command');
  expect(copy).toBeDefined();
  copy?.click();
  expect(writeText).toHaveBeenCalledWith(`anima project build inspect-image ${id} 1`);
  expect(document.body.textContent).toContain('source commit remains unverified');
  expect(document.body.textContent).toContain('pull access');
  expect(fake.requests.map((row) => row.operation)).toEqual(['ProjectBuildList', 'ProjectBuildLog']);
});

it.each([
  { id: id + ' --help' }, { id: '00000000-0000-0000-0000-000000000000' },
  { projectId: crypto.randomUUID() }, { state: 'FAILED' }, { state: 'RUNNING' },
  { attempt: 0 }, { attempt: -1 }, { attempt: 1.5 }, { attempt: 2_147_483_648 },
  { build: { ...job.build, recipe: 'desktop_release' } },
])('withholds inspection for an invalid or unrelated source attempt %j', async (change) => {
  await open(change);
  expect(document.body.textContent).not.toContain('inspect-image');
});
