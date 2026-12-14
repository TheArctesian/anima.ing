// @vitest-environment jsdom
import { expect, it } from 'vitest';
import { chipFacts, shortAge } from './chip';
import { dropOf, newGroupName, targetOf } from './drop';
import { repository, resource } from '../projects.fixture';

const loose = (id: string) => ({ kind: 'project', id, group: null }) as const;

it('PRO-073: a loose project dropped on a loose project makes a group of the two', () => {
  expect(dropOf('a', null, loose('b'))).toEqual({ kind: 'create', projects: ['b', 'a'] });
});

it('PRO-073: a project dropped on a folder, or on a project in it, joins that group', () => {
  expect(dropOf('a', null, { kind: 'folder', id: 'g1' })).toEqual({ kind: 'put', group: 'g1' });
  expect(dropOf('a', 'g2', { kind: 'project', id: 'b', group: 'g1' })).toEqual({ kind: 'put', group: 'g1' });
});

it('PRO-073: a project in a group dropped on the desk, or on a loose project, leaves its group', () => {
  expect(dropOf('a', 'g1', { kind: 'desk' })).toEqual({ kind: 'put', group: null });
  expect(dropOf('a', 'g1', loose('b'))).toEqual({ kind: 'put', group: null });
});

it('PRO-073: a drop where the project already is, or on nothing, changes nothing', () => {
  for (const [from, target] of [
    [null, { kind: 'desk' }],
    ['g1', { kind: 'folder', id: 'g1' }],
    ['g1', { kind: 'project', id: 'b', group: 'g1' }],
    [null, loose('a')],
    [null, null],
  ] as const) {
    expect(dropOf('a', from, target)).toEqual({ kind: 'none' });
  }
});

it('PRO-073: the target is the first marked element under the pointer', () => {
  document.body.innerHTML = `<div data-drop="desk"><p id="plain"></p><div data-drop="folder" data-group="g1"><span id="in"></span></div><a data-drop="project" data-project="p1" id="chip"></a></div>`;
  const at = (id: string) => [document.getElementById(id) as Element];
  expect(targetOf(at('in'))).toEqual({ kind: 'folder', id: 'g1' });
  expect(targetOf(at('chip'))).toEqual(loose('p1'));
  expect(targetOf(at('plain'))).toEqual({ kind: 'desk' });
  expect(targetOf([])).toBeNull();
  document.body.insertAdjacentHTML('beforeend', '<div data-drop="desk"><button id="scrim" data-drop-pass></button></div>');
  expect(targetOf([...at('scrim'), ...at('in')])).toEqual({ kind: 'folder', id: 'g1' });
});

it('PRO-073: a group made by a drop takes the first free name', () => {
  expect(newGroupName([])).toBe('New group');
  expect(newGroupName(['new group', 'New group 2'])).toBe('New group 3');
});

it('PRO-074: a box shows the logo of its language, else the logo of git, and never letters', () => {
  const now = new Date('2026-12-09T12:00:00Z');
  const rust = chipFacts({ repositories: [repository('r', 'a/b', { primaryLanguage: 'Rust', lastCommitAt: '2026-12-09T08:00:00Z' })], resources: [resource('x', { state: 'CONFIRMED' })] }, now);
  expect(rust).toEqual({ mark: 'simple-icons:rust', line: 'Rust · 4 h', deployed: true });
  const bare = chipFacts({ repositories: [repository('r', 'a/b', { primaryLanguage: 'COBOL' })], resources: [] }, now);
  expect(bare).toEqual({ mark: 'simple-icons:git', line: 'COBOL', deployed: false });
  expect(chipFacts({ repositories: [], resources: [] }, now).line).toBe('No language');
  expect([shortAge('2026-11-18T12:00:00Z', now), shortAge('2023-12-01T12:00:00Z', now)]).toEqual(['3 w', '3 y']);
});
