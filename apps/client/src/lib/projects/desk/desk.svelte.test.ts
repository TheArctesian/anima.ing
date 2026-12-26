// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import { pointer } from '$lib/motion/drag/pointer.fixture';
import { runs } from '$lib/motion/engine.fixture';
import { projectsApi, type Project } from '../api';
import { ProjectGroups } from '../groups/groups.svelte';
import { SharedProjectGroups } from '../groups/shared.svelte';
import { fakeHub, PREVIEW_DATA, repository, type FakeHub } from '../projects.fixture';
import ProjectsScreen from '../ProjectsScreen.svelte';
import { ProjectsStore } from '../store.svelte';
import { HOLD_MS } from './drag.svelte';
import type { HubResult } from '$lib/hub/hub';

vi.mock('$app/paths', () => ({ resolve: (path: string) => path }));
vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

const PROJECTS: readonly Project[] = [
  { id: 'p1', slug: 'site', name: 'site', repositories: [repository('r1', 'me/site', { primaryLanguage: 'TypeScript' })], resources: [] },
  { id: 'p2', slug: 'bot', name: 'bot', repositories: [repository('r2', 'me/bot', { primaryLanguage: 'Python' })], resources: [] },
  { id: 'p3', slug: 'notes', name: 'notes', repositories: [repository('r3', 'me/notes')], resources: [] },
];

let app: ReturnType<typeof mount> | undefined;
let ids = 0;

beforeEach(() => {
  installAnimations();
  localStorage.clear();
  localStorage.setItem('anima.projects.showBy', 'group');
  ids = 0;
});

afterEach(async () => {
  vi.useRealTimers();
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

async function openDesk(groups: ProjectGroups | SharedProjectGroups = new ProjectGroups(localStorage, () => `g${String((ids += 1))}`), hub: FakeHub = fakeHub(PROJECTS)): Promise<void> {
  const store = new ProjectsStore(projectsApi(hub));
  await store.load();
  app = mount(ProjectsScreen, { target: document.body, props: { store, projectGroups: groups } });
  flushSync();
}

const settle = async () => {
  for (let turn = 0; turn < 5; turn += 1) await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
};
/** Ends each running motion, such as a box gliding back to its place. */
async function finishMotion(): Promise<void> {
  await settle();
  for (const run of runs.splice(0)) run.finish();
  await settle();
}
const chip = (name: string) => [...document.querySelectorAll<HTMLElement>('a[data-drop="project"]')].find((each) => each.querySelector('.name')?.textContent === name) as HTMLElement;
const folder = (name: string) => document.querySelector<HTMLElement>(`.folder button[aria-label^="${name},"]`) as HTMLElement;
/** The folders by their label, then the loose boxes by their name. */
const desk = () => [
  ...[...document.querySelectorAll('.folder button')].map((each) => each.getAttribute('aria-label')),
  ...[...document.querySelectorAll('.loose .name')].map((each) => each.textContent),
];

function pointAt(...elements: Element[]): void {
  Object.defineProperty(document, 'elementsFromPoint', { configurable: true, value: () => elements });
}

/** Presses `from`, moves past the start distance over `to`, and lets go there. */
async function dragOnto(from: HTMLElement, to: Element): Promise<void> {
  from.dispatchEvent(pointer('pointerdown', 0, 0));
  pointAt(to);
  window.dispatchEvent(pointer('pointermove', 10, 20, 20));
  flushSync();
  window.dispatchEvent(pointer('pointerup', 20, 20, 20));
  await settle();
}

it('PRO-072: each group is a folder that shows its projects, and a project in no group is a box with its logo, not letters', async () => {
  const groups = new ProjectGroups(localStorage, () => 'g1');
  groups.create('Tools', ['p2']);
  await openDesk(groups);
  expect(desk()).toEqual(['Tools, 1 project', 'notes', 'site']);
  expect(folder('Tools').querySelectorAll('.mini svg')).toHaveLength(1);
  expect(chip('site').textContent).toContain('TypeScript');
  expect(chip('notes').textContent).toContain('No language');
  expect([chip('site').querySelector('.mark svg') !== null, chip('site').querySelector('.mark')?.textContent.trim()]).toEqual([true, '']);
  folder('Tools').click();
  flushSync();
  expect(document.querySelector('section[aria-label="Tools"]')?.textContent).toContain('bot');
});

it('PRO-074: a custom social preview shows in its box and folder, read once; an image of a different type keeps the logo', async () => {
  const preview = (mediaType: string) => ({ preview: { mediaType, byteSize: 9 } });
  const hub = fakeHub([
    { ...PROJECTS[0], repositories: [repository('r1', 'me/site', { primaryLanguage: 'TypeScript', ...preview('image/png') })] },
    { ...PROJECTS[1], repositories: [repository('r2', 'me/bot', preview('image/webp'))] },
    { ...PROJECTS[2], repositories: [repository('r3', 'me/notes', preview('image/svg+xml'))] },
  ]);
  const groups = new ProjectGroups(localStorage, () => 'g1');
  groups.create('Tools', ['p2']);
  await openDesk(groups, hub);
  await settle();
  expect(chip('site').querySelector('.mark img')?.getAttribute('src')).toBe(`data:image/png;base64,${PREVIEW_DATA}`);
  expect(folder('Tools').querySelector('.mini img')?.getAttribute('src')).toBe(`data:image/webp;base64,${PREVIEW_DATA}`);
  expect([chip('notes').querySelector('.mark img'), chip('notes').querySelector('.mark svg') !== null]).toEqual([null, true]);
  folder('Tools').click();
  await settle();
  expect(chip('bot').querySelector('.mark img')).not.toBeNull();
  expect(hub.sent.filter((each) => each.startsWith('ProjectPreview')).toSorted()).toEqual(['ProjectPreview:bot', 'ProjectPreview:notes', 'ProjectPreview:site']);
});

it('PRO-074: a hub older than the previews lists the projects with their logos and keeps leave out working', async () => {
  const hub = fakeHub([
    { ...PROJECTS[0], repositories: [repository('r1', 'me/site', { primaryLanguage: 'TypeScript', preview: { mediaType: 'image/png', byteSize: 9 } })] },
    ...PROJECTS.slice(1),
  ]);
  hub.older = true;
  const store = new ProjectsStore(projectsApi(hub));
  await store.load();
  app = mount(ProjectsScreen, { target: document.body, props: { store, projectGroups: new ProjectGroups(localStorage, () => 'g1') } });
  await settle();
  expect(desk()).toEqual(['bot', 'notes', 'site']);
  expect(document.querySelector('[role="alert"]')).toBeNull();
  expect([chip('site').querySelector('.mark img'), chip('site').querySelector('.mark svg') !== null]).toEqual([null, true]);
  await store.leaveOut('r1');
  await settle();
  expect(desk()).toEqual(['bot', 'notes']);
  expect(hub.sent).toEqual(['LeaveOutRepositoryPlain:r1']);
  // The first load asks for both lists at once, so each is refused once; nothing after it asks for the sizes.
  expect(hub.refused).toEqual(['Projects', 'Projects']);
});

it('PRO-073: a box dropped on a box makes a group of the two, with its name selected to type over', async () => {
  await openDesk();
  await dragOnto(chip('bot'), chip('site'));
  expect(desk()).toEqual(['New group, 2 projects', 'notes']);
  const field = document.querySelector<HTMLInputElement>('input[aria-label="Group name"]') as HTMLInputElement;
  expect([document.activeElement === field, field.selectionStart, field.selectionEnd]).toEqual([true, 0, 'New group'.length]);
  field.value = 'Bots';
  field.dispatchEvent(new Event('input', { bubbles: true }));
  field.form?.requestSubmit();
  await settle();
  expect(desk()).toEqual(['Bots, 2 projects', 'notes']);
  expect(document.querySelector('input[aria-label="Group name"]')).toBeNull();
});

it('PRO-073: a box joins a folder, leaves it for the desk, and the click that ends a drag opens nothing', async () => {
  const groups = new ProjectGroups(localStorage, () => 'g1');
  groups.create('Tools', ['p2']);
  await openDesk(groups);
  await dragOnto(chip('notes'), folder('Tools'));
  expect(desk()).toEqual(['Tools, 2 projects', 'site']);
  folder('Tools').click();
  flushSync();
  await dragOnto(chip('notes'), document.querySelector('[data-drop="desk"]') as Element);
  expect(desk()).toEqual(['Tools, 1 project', 'notes', 'site']);
  chip('site').dispatchEvent(pointer('pointerdown', 0, 0));
  window.dispatchEvent(pointer('pointermove', 10, 20, 20));
  window.dispatchEvent(pointer('pointerup', 20, 20, 20));
  const click = new MouseEvent('click', { bubbles: true, cancelable: true });
  chip('site').dispatchEvent(click);
  expect(click.defaultPrevented).toBe(true);
  await finishMotion();
  expect(document.querySelector('.drag-ghost')).toBeNull();
});

it('PRO-073: a box held over a closed folder opens it', async () => {
  const groups = new ProjectGroups(localStorage, () => 'g1');
  groups.create('Tools', ['p2']);
  await openDesk(groups);
  vi.useFakeTimers();
  chip('site').dispatchEvent(pointer('pointerdown', 0, 0));
  pointAt(folder('Tools'));
  window.dispatchEvent(pointer('pointermove', 10, 20, 20));
  vi.advanceTimersByTime(HOLD_MS);
  flushSync();
  expect(folder('Tools').getAttribute('aria-expanded')).toBe('true');
  // The open folder lies over the scrim and the desk: the pointer in it stays in the folder, and the folder stays open.
  const panel = document.querySelector('section.group-panel') as Element;
  pointAt(document.querySelector('.scrim') as Element, panel);
  window.dispatchEvent(pointer('pointermove', 20, 30, 30));
  flushSync();
  vi.advanceTimersByTime(1000);
  flushSync();
  vi.useRealTimers();
  window.dispatchEvent(pointer('pointerup', 30, 30, 30));
  await settle();
  expect(desk()).toEqual(['Tools, 2 projects', 'notes']);
  expect(document.querySelector('section.group-panel')).not.toBeNull();
});

it('PRO-073: a box dragged out of an open folder closes it, and lands on the desk out of the group', async () => {
  const groups = new ProjectGroups(localStorage, () => 'g1');
  groups.create('Tools', ['p2', 'p3']);
  await openDesk(groups);
  folder('Tools').click();
  await settle();
  vi.useFakeTimers();
  chip('bot').dispatchEvent(pointer('pointerdown', 0, 0));
  pointAt(chip('notes'));
  window.dispatchEvent(pointer('pointermove', 10, 20, 20));
  flushSync();
  vi.advanceTimersByTime(1000);
  flushSync();
  expect(folder('Tools').getAttribute('aria-expanded')).toBe('true');
  pointAt(document.querySelector('[data-drop="desk"]') as Element);
  window.dispatchEvent(pointer('pointermove', 10, 30, 30));
  flushSync();
  vi.advanceTimersByTime(300);
  flushSync();
  expect(folder('Tools').getAttribute('aria-expanded')).toBe('false');
  vi.useRealTimers();
  window.dispatchEvent(pointer('pointerup', 20, 20, 20));
  await settle();
  expect(desk()).toEqual(['Tools, 1 project', 'bot', 'site']);
});

it('PRO-073: Escape during a drag puts the box back with no change, and so does leaving the screen', async () => {
  const groups = new ProjectGroups(localStorage, () => 'g1');
  groups.create('Tools', ['p2']);
  await openDesk(groups);
  chip('site').dispatchEvent(pointer('pointerdown', 0, 0));
  pointAt(folder('Tools'));
  window.dispatchEvent(pointer('pointermove', 10, 20, 20));
  window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }));
  window.dispatchEvent(pointer('pointerup', 20, 20, 20));
  await finishMotion();
  expect([desk(), document.querySelector('.drag-ghost')]).toEqual([['Tools, 1 project', 'notes', 'site'], null]);
  chip('site').dispatchEvent(pointer('pointerdown', 0, 0));
  window.dispatchEvent(pointer('pointermove', 10, 20, 20));
  expect(document.querySelector('.drag-ghost')).not.toBeNull();
  if (app !== undefined) await unmount(app);
  app = undefined;
  window.dispatchEvent(pointer('pointerup', 20, 20, 20));
  await settle();
  expect([document.querySelector('.drag-ghost'), groups.members('g1')]).toEqual([null, ['p2']]);
});

it('PRO-073: no second drag starts while the hub answers a drop', async () => {
  let answer: (value: HubResult<unknown>) => void = () => undefined;
  const hub = {
    request: (document: { definitions: { name?: { value: string } }[] }) =>
      document.definitions[0]?.name?.value === 'SharedProjectGroups'
        ? Promise.resolve({ ok: true, value: { projectGroups: [{ id: 'g1', name: 'Tools', projectIds: ['p2'] }] } })
        : new Promise((resolve) => (answer = resolve)),
  };
  const shared = new SharedProjectGroups(hub as unknown as ConstructorParameters<typeof SharedProjectGroups>[0]);
  await shared.refresh();
  await openDesk(shared);
  await dragOnto(chip('notes'), folder('Tools'));
  chip('site').dispatchEvent(pointer('pointerdown', 0, 0));
  window.dispatchEvent(pointer('pointermove', 10, 40, 40));
  expect(document.querySelectorAll('.drag-ghost')).toHaveLength(1);
  answer({ ok: false, error: { code: 'CONFLICT', message: 'Busy.' } });
  await finishMotion();
  expect(document.querySelectorAll('.drag-ghost')).toHaveLength(0);
});

it('PRO-073: a change that the hub refuses puts the box back and shows the words of the hub', async () => {
  const hub = {
    request: (document: { definitions: { name?: { value: string } }[] }) =>
      Promise.resolve(
        document.definitions[0]?.name?.value === 'SharedProjectGroups'
          ? { ok: true, value: { projectGroups: [{ id: 'g1', name: 'Tools', projectIds: ['p2'] }] } }
          : { ok: false, error: { code: 'CONFLICT', message: 'The group is full.' } },
      ),
  };
  const shared = new SharedProjectGroups(hub as unknown as ConstructorParameters<typeof SharedProjectGroups>[0]);
  await shared.refresh();
  await openDesk(shared);
  await dragOnto(chip('notes'), folder('Tools'));
  expect(desk()).toEqual(['Tools, 1 project', 'notes', 'site']);
  expect(document.body.textContent).toContain('The group is full. Nothing moved.');
  await finishMotion();
  expect(document.querySelector('.drag-ghost')).toBeNull();
});

it('PRO-073: on a touch screen a long press starts the drag, and a finger that moves first scrolls the page', async () => {
  await openDesk();
  vi.useFakeTimers();
  const touch = (event: PointerEvent) => Object.defineProperty(event, 'pointerType', { value: 'touch' });
  chip('bot').dispatchEvent(touch(pointer('pointerdown', 0, 0)));
  window.dispatchEvent(touch(pointer('pointermove', 10, 30, 0)));
  vi.advanceTimersByTime(1000);
  expect(document.querySelector('.drag-ghost')).toBeNull();
  chip('bot').dispatchEvent(touch(pointer('pointerdown', 0, 0)));
  vi.advanceTimersByTime(1000);
  flushSync();
  expect(document.querySelector('.drag-ghost')).not.toBeNull();
  pointAt(chip('site'));
  vi.useRealTimers();
  window.dispatchEvent(touch(pointer('pointerup', 20, 0)));
  await settle();
  expect(desk()).toEqual(['New group, 2 projects', 'notes']);
});

it('PRO-073: cancelling composition keeps the folder and name field open', async () => {
  await openDesk();
  await dragOnto(chip('bot'), chip('site'));
  const field = document.querySelector<HTMLInputElement>('input[aria-label="Group name"]') ?? expect.fail('missing name field');
  field.value = '東京';
  field.dispatchEvent(new Event('input', { bubbles: true }));
  for (const ime of [{ isComposing: true }, { keyCode: 229 }]) {
    field.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, ...ime }));
    await settle();
    expect(document.activeElement).toBe(field);
    expect(field.value).toBe('東京');
  }
  field.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
  await settle();
  expect(field.isConnected).toBe(false);
  expect(document.querySelector('.group-panel')).not.toBeNull();
  expect(desk()).toEqual(['New group, 2 projects', 'notes']);
});
