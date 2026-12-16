// @vitest-environment jsdom
import { flushSync, mount, tick, unmount } from 'svelte';
import { afterEach, expect, it } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { FIXTURE_PROJECTS } from '$lib/projects/projects.fixture';
import { sourceBuildApi } from '$lib/projects/builds/api';
import Builds from './Builds.svelte';
import Projects from './Projects.svelte';

let app: ReturnType<typeof mount>;
afterEach(async () => {
  await unmount(app);
  document.body.replaceChildren();
  sessionStorage.removeItem('anima.hosting.inspector.width');
});
async function settle() {
  await tick();
  await tick();
  flushSync();
}
async function click(selector: string) {
  const button = document.querySelector<HTMLButtonElement>(selector);
  expect(button).toBeTruthy();
  button?.focus();
  button?.click();
  await settle();
}
const job = { id: 'job-one', projectId: 'p1', type: 'build', attempt: 1, state: 'RUNNING',
  createdAt: '2026-12-15T08:00:00Z', build: { recipe: 'source_image_v1', commit: 'aaabbbccc', target: 'linux_arm64' } };

it('H168 filters the loaded projects and reads history only for the inspected project', async () => {
  const fake = fakeHub();
  app = mount(Projects, { target: document.body, props: { projects: FIXTURE_PROJECTS, api: sourceBuildApi(fake.hub) } });
  await settle();
  const input = document.querySelector('input');
  if (!input) throw new Error('Missing project filter');
  input.value = 'acme-site';
  input.dispatchEvent(new Event('input'));
  await settle();
  expect(document.querySelectorAll('button.columns')).toHaveLength(1);
  expect(fake.requests).toHaveLength(0);
  await click('button.columns');
  expect(fake.requests).toEqual([{ operation: 'ProjectBuildList', variables: { project: 'p1', first: 20 } }]);
  expect(document.body.textContent).toContain('History unavailable');
  await click('.full-link');
  expect(document.querySelector('.detail')?.textContent).toContain('acme/acme-site');
  await click('.back');
  await click('button[aria-label="Close inspector"]');
  expect(input.value).toBe('acme-site');
  expect(document.activeElement).toBe(document.querySelector('button.columns'));
});

it('H161 and H168 open logs on demand and withhold a mismatched attempt', async () => {
  const fake = fakeHub({
    ProjectBuildList: { jobs: { nodes: [job, { ...job, id: 'second', state: 'DONE' }] } },
    ProjectBuildLog: { job: { job: { ...job, attempt: 2 }, log: 'other attempt' } },
  });
  app = mount(Builds, { target: document.body, props: { project: FIXTURE_PROJECTS[0], api: sourceBuildApi(fake.hub) } });
  await settle();
  await click('button.columns');
  expect(fake.requests).toHaveLength(1);
  await click('.drawer button');
  expect(fake.requests.at(-1)?.operation).toBe('ProjectBuildLog');
  expect(document.body.textContent).toContain('Could not confirm');
  expect(document.body.textContent).not.toContain('other attempt');
  await click('.full-link');
  await click('button[aria-label="Next"]');
  expect(document.querySelector('.detail')?.textContent).toContain('second');
  expect(document.body.textContent).not.toContain('Could not confirm');
});
