import { expect, it } from 'vitest';
import { isNode, placeEntries, placeWords } from './places';
import { chosenRepository, repositoryGroups, shortName, UNGROUPED, type PickerProject } from './repositories';

const repo = (id: string, fullName: string, change: { archived?: boolean; gone?: boolean } = {}) => ({ id, fullName, archived: false, gone: false, ...change });

const PROJECTS: PickerProject[] = [
  { id: 'p-acc', name: 'Accounting', group: null, repositories: [repo('r-acc', 'okita/accounting')] },
  { id: 'p-site', name: 'Site', group: { id: 'g-a', name: 'anima' }, repositories: [repo('r-site', 'TheArctesian/anima-site'), repo('r-old', 'TheArctesian/old', { archived: true })] },
  { id: 'p-school', name: 'School', group: { id: 'g-s', name: 'School' }, repositories: [repo('r-final', 'okita/25A-Final')] },
  { id: 'p-hub', name: 'Hub', group: { id: 'g-a', name: 'anima' }, repositories: [repo('r-hub', 'TheArctesian/anima.ing'), repo('r-gone', 'TheArctesian/gone', { gone: true })] },
  { id: 'p-agora', name: 'Agora', repositories: [repo('r-agora', 'okita/agora')] },
];

it('THR-293: the repositories show by project group, groups by name with the case ignored, and "Ungrouped" last', () => {
  const groups = repositoryGroups(PROJECTS, '');
  expect(groups.map((group) => group.name)).toEqual(['anima', 'School', UNGROUPED]);
  expect(groups[0]?.repositories.map((choice) => choice.fullName)).toEqual(['TheArctesian/anima-site', 'TheArctesian/anima.ing']);
  expect(groups[2]?.repositories.map((choice) => choice.fullName)).toEqual(['okita/accounting', 'okita/agora']);
});

it('THR-293: an archived or gone repository is not offered, and a chosen one keeps the ID of its project', () => {
  const all = repositoryGroups(PROJECTS, '').flatMap((group) => group.repositories.map((choice) => choice.repositoryId));
  expect(all).not.toContain('r-old');
  expect(all).not.toContain('r-gone');
  expect(chosenRepository(PROJECTS, 'p-hub', 'r-hub')).toEqual({ projectId: 'p-hub', repositoryId: 'r-hub', fullName: 'TheArctesian/anima.ing' });
  expect(chosenRepository(PROJECTS, 'p-site', 'r-hub')).toBeUndefined();
});

it('THR-293: the search finds a repository by its name, its project or its group, and drops the empty groups', () => {
  expect(repositoryGroups(PROJECTS, 'FINAL').map((group) => group.name)).toEqual(['School']);
  expect(repositoryGroups(PROJECTS, 'anima').flatMap((group) => group.repositories.map((choice) => choice.repositoryId))).toEqual(['r-site', 'r-hub']);
  expect(repositoryGroups(PROJECTS, 'agora')[0]).toEqual({ name: UNGROUPED, repositories: [{ projectId: 'p-agora', repositoryId: 'r-agora', fullName: 'okita/agora' }] });
  expect(repositoryGroups(PROJECTS, 'nothing like it')).toEqual([]);
});

it('a chip names a repository by the part after its owner', () => {
  expect(shortName('TheArctesian/anima.ing')).toBe('anima.ing');
  expect(shortName('github.com/acme/web')).toBe('web');
});

const DEVICES = [
  { id: 'd-mac', name: 'MacBook Pro', os: 'MACOS' as const, status: 'UP' as const },
  { id: 'd-baz', name: 'bazzite', os: 'LINUX' as const, status: 'DOWN' as const },
  { id: 'd-fw', name: 'framework', os: 'LINUX' as const, status: 'UP' as const },
];

it('THR-291: "Runs on" lists any device first, then this computer and the hub, then the nodes that can be chosen and the others', () => {
  const entries = placeEntries(DEVICES, { here: { name: 'framework', os: 'LINUX' }, hubReady: true });
  expect(entries.map((entry) => entry.name)).toEqual(['Any device', 'This computer', 'The hub', 'MacBook Pro', 'bazzite']);
  expect(entries.find((entry) => entry.id === 'd-baz')).toMatchObject({ choosable: false, up: false, note: 'Down' });
  expect(entries[0]).toMatchObject({ note: 'The hub picks the least busy of these', choosable: true });
  expect(entries.find((entry) => entry.id === 'hub')).toMatchObject({ note: 'Ready', up: true });
});

it('a node that offered no folder of the repository is grey; a hub whose runner is not ready says so and can still be chosen', () => {
  const entries = placeEntries(DEVICES, { hubReady: false, offered: new Set(['d-fw']) });
  expect(entries.filter((entry) => entry.choosable).map((entry) => entry.id)).toEqual(['any', 'hub', 'd-fw']);
  expect(entries.find((entry) => entry.id === 'd-mac')?.note).toBe('No folder of this repository');
  expect(entries.find((entry) => entry.id === 'hub')).toMatchObject({ note: 'Not ready', up: false });
});

it('a place is said in words on its chip', () => {
  const names = new Map([['d-fw', 'framework']]);
  expect(['any', 'hub', 'here', 'd-fw', 'd-unknown'].map((id) => placeWords(id, names))).toEqual(['Any device', 'The hub', 'This computer', 'framework', 'A node']);
  expect(['any', 'hub', 'here', 'd-fw'].map(isNode)).toEqual([false, false, false, true]);
});
