import { expect, it } from 'vitest';
import { ANSWER, session } from '../agent-usage.fixture';
import { ALL_REPOSITORIES, modelKey, repositoryRows, sessionsOf } from './facets';

const SESSIONS = [
  session({ id: 'a' }),
  session({ id: 'b', source: 'CODEX', model: 'gpt-5-codex', repository: 'github.com/acme/blog' }),
  session({ id: 'c', repository: null }),
];
const ids = (rows: readonly { id: string }[]) => rows.map((each) => each.id);

it('AIS-025: the sessions of a model line are those of its program and model', () => {
  expect(ids(sessionsOf('model', modelKey({ source: 'CODEX', model: 'gpt-5-codex' }), SESSIONS))).toEqual(['b']);
  expect(ids(sessionsOf('model', modelKey({ source: 'CLAUDE_CODE', model: 'claude-opus-4' }), SESSIONS))).toEqual(['a', 'c']);
});

it('AIS-025: the sessions of a device line are those of its device', () => {
  expect(ids(sessionsOf('device', 'd-mac', SESSIONS))).toEqual(['a', 'b', 'c']);
  expect(sessionsOf('device', 'd-nas', SESSIONS)).toEqual([]);
});

it('AIS-025: the sessions of a repository line, of the line with no repository and of all', () => {
  expect(ids(sessionsOf('repository', 'github.com/acme/blog', SESSIONS))).toEqual(['b']);
  expect(ids(sessionsOf('repository', '', SESSIONS))).toEqual(['c']);
  expect(ids(sessionsOf('repository', ALL_REPOSITORIES, SESSIONS))).toEqual(['a', 'b', 'c']);
});

it('AU-14: the repository lines have All repositories first and pinned, the newest use next, and the use with no repository last and fixed', () => {
  const rows = repositoryRows(ANSWER, 7, '2026-11-17', 'github.com/');
  expect(rows.map((each) => each.name)).toEqual(['All repositories', 'acme/anima', 'acme/blog', 'No repository']);
  expect(rows[0]).toMatchObject({ pinned: true, detail: '7 days', key: ALL_REPOSITORIES });
  expect(rows.at(-1)).toMatchObject({ fixed: true, key: '' });
  expect(rows[1]?.sums?.sessions).toBe(10);
});
