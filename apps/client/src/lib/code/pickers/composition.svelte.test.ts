// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import ProjectPicker from '../draft/ProjectPicker.svelte';
import RepositoryPicker from './RepositoryPicker.svelte';

let app: ReturnType<typeof mount> | undefined;
const project = { folder: '/work/demo', name: 'Demo', count: 1 };

beforeEach(() => {
  installAnimations();
});

afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  document.body.innerHTML = '';
});

function search(): HTMLInputElement {
  flushSync();
  const field = document.querySelector('input');
  if (!field) throw new Error('No search field');
  field.focus();
  return field;
}

function key(field: HTMLInputElement, name: string, init: KeyboardEventInit = {}) {
  const event = new KeyboardEvent('keydown', { bubbles: true, cancelable: true, key: name, ...init });
  field.dispatchEvent(event);
  flushSync();
  return event.defaultPrevented;
}

it('DS-10: a project search with no results cannot activate the hidden Add project row', () => {
  const onAdd = vi.fn();
  const onChoose = vi.fn();
  app = mount(ProjectPicker, { target: document.body, props: {
    open: true, projects: [project], folder: null, words: 'Choose a project', onChoose, onAdd,
  } });
  const field = search();
  field.value = 'absent';
  field.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  for (const command of ['ArrowUp', 'ArrowDown', 'Enter']) key(field, command);
  expect(onAdd).not.toHaveBeenCalled();
  expect(onChoose).not.toHaveBeenCalled();
  expect(field.hasAttribute('aria-activedescendant')).toBe(false);
  expect(document.activeElement).toBe(field);
  field.value = 'Demo';
  field.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  expect(document.getElementById(field.getAttribute('aria-activedescendant') ?? '')?.textContent).toContain('Demo');
  key(field, 'Enter');
  expect(onChoose).toHaveBeenCalledWith(project.folder);
});

for (const init of [{ isComposing: true }, { keyCode: 229 }]) {
  it(`DS-10: keep project and repository searches open while composing ${JSON.stringify(init)}`, async () => {
    const onChoose = vi.fn();
    const repository = { id: 'repo', fullName: 'demo/repo', archived: false, gone: false };
    for (const kind of ['project', 'repository']) {
      app = kind === 'project'
        ? mount(ProjectPicker, { target: document.body, props: { open: true, projects: [project], folder: null, words: 'Choose', onChoose } })
        : mount(RepositoryPicker, { target: document.body, props: {
            open: true, projects: [{ id: 'demo', name: 'Demo', group: null, repositories: [repository] }],
            projectId: '', repositoryId: '', onChoose,
          } });
      const field = search();
      for (const command of ['ArrowDown', 'Enter', 'Escape']) {
        expect(key(field, command, init)).toBe(false);
        expect(document.activeElement).toBe(field);
      }
      expect(onChoose).not.toHaveBeenCalled();
      key(field, 'Enter');
      expect(onChoose).toHaveBeenCalledTimes(1);
      onChoose.mockClear();
      await unmount(app);
      app = undefined;
    }
  });
}
