// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it } from 'vitest';
import HostingSections from './HostingSections.svelte';
import { HOSTING_SECTIONS, sectionOf } from './sections';

let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  sessionStorage.removeItem('anima.hosting.compact');
  sessionStorage.removeItem('anima.hosting.models-folded');
  document.body.replaceChildren();
});

function open(path: string, online: number | null) {
  const props = $state({ current: sectionOf(path), online, projectsOn: true });
  app = mount(HostingSections, { target: document.body, props });
  flushSync();
  return props;
}

function toggle(name: string) {
  const button = document.querySelector<HTMLButtonElement>(`button[aria-label="${name}"]`);
  expect(button).not.toBeNull();
  button?.click();
  flushSync();
}

function links() {
  return Array.from(document.querySelectorAll('nav a'), (link) => [link.getAttribute('href'), link.getAttribute('aria-label')]);
}

it('H129: compact navigation keeps all ten named links and restores the Models disclosure', () => {
  open('/hosting/catalogue', 2);
  const expected = HOSTING_SECTIONS.map(({ path, title }) => [path, title]);
  expect(links()).toEqual(expected);
  toggle('Model sections');
  expect(links()).toHaveLength(8);
  toggle('Collapse Hosting sidebar');
  expect(links()).toEqual(expected);
  expect(document.querySelector('a[aria-current="page"]')?.getAttribute('href')).toBe('/hosting/catalogue');
  toggle('Expand Hosting sidebar');
  expect(links()).toHaveLength(8);
  toggle('Model sections');
  expect(links()).toEqual(expected);
});

it('H129: navigation to a model child reveals its active link and keeps the model overview reachable', () => {
  const props = open('/hosting', null);
  toggle('Model sections');
  for (const path of ['/hosting/library', '/hosting/hugging-face']) {
    props.current = sectionOf(path);
    flushSync();
    expect(document.querySelectorAll('a[aria-current="page"]')).toHaveLength(1);
    expect(document.querySelector('a[aria-current="page"]')?.getAttribute('href')).toBe(path);
    expect(document.querySelector('a[href="/hosting/models"]')).not.toBeNull();
    toggle('Model sections');
  }
});

it('H129: a missing machine list is distinct from a measured zero', () => {
  const props = open('/hosting/machines', null);
  expect(document.body.textContent).toContain('Online count unavailable');
  for (const count of [0, 1, 2]) {
    props.online = count;
    flushSync();
    expect(document.body.textContent).toContain(count === 1 ? '1 SSH machine online' : `${String(count)} SSH machines online`);
  }
});

it('H129: Hugging Face uses the registered vector mark without repeating its accessible name', () => {
  open('/hosting/hugging-face', 1);
  for (const name of ['Collapse Hosting sidebar', 'Expand Hosting sidebar']) {
    const link = document.querySelector('a[href="/hosting/hugging-face"]');
    expect(link?.getAttribute('aria-label')).toBe('Hugging Face');
    expect(link?.querySelectorAll('svg[aria-hidden="true"][viewBox="0 0 24 24"] path')).toHaveLength(6);
    expect(link?.textContent).not.toContain('🤗');
    toggle(name);
  }
});

it('H129: a new page in the same window keeps compact mode and the Models preference', async () => {
  open('/hosting', 2);
  toggle('Model sections');
  toggle('Collapse Hosting sidebar');
  if (app !== undefined) await unmount(app);
  open('/hosting/routes', 2);
  expect(links()).toHaveLength(10);
  toggle('Expand Hosting sidebar');
  expect(links()).toHaveLength(8);
  if (app !== undefined) await unmount(app);
  open('/hosting/library', 2);
  expect(links()).toHaveLength(10);
  expect(document.querySelector('a[aria-current="page"]')?.getAttribute('href')).toBe('/hosting/library');
});

it('H148 keeps the phone menu separate from the saved desktop width', () => {
  open('/hosting/library', 1);
  const menu = document.querySelector('button[aria-label="Hosting menu"]');
  expect(menu?.getAttribute('aria-expanded')).toBe('false');
  toggle('Hosting menu');
  expect(menu?.getAttribute('aria-expanded')).toBe('true');
  expect(document.querySelector('nav')?.classList.contains('compact')).toBe(false);
  toggle('Hosting menu');
  expect(menu?.getAttribute('aria-expanded')).toBe('false');
});

it('H168 keeps both development links behind the Projects extension in either sidebar state', () => {
  const props = open('/hosting', 1);
  props.projectsOn = false;
  flushSync();
  expect(links()).toHaveLength(8);
  toggle('Collapse Hosting sidebar');
  expect(links().some(([path]) => path === '/hosting/projects' || path === '/hosting/builds')).toBe(false);
  props.projectsOn = true;
  flushSync();
  expect(links()).toHaveLength(10);
});
