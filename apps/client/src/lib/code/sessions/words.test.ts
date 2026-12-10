import { expect, it } from 'vitest';
import { aReference, NODES } from './sessions.fixture';
import { byNode, readWords, sessionLine, sessionTitle } from './words';

it('THR-286: the second line of an imported session names its node first', () => {
  expect(sessionLine(aReference(), NODES)).toBe('studio-mac · github.com/acme/web');
  expect(sessionLine(aReference({ repository: null, program: 'codex', deviceId: 'gone' }), NODES)).toBe('a computer · Codex');
});

it('OD-THR148: a session that its node no longer lists says so', () => {
  expect(sessionLine(aReference({ listed: false }), NODES)).toBe('studio-mac · github.com/acme/web · no longer on the node');
});

it('THR-288: the content shows only when read; a node that is down or does not share says so (R-769)', () => {
  expect(readWords('READ', 'studio-mac')).toBeNull();
  expect(readWords('NODE_DOWN', 'studio-mac')).toBe('On studio-mac, which is down');
  expect(readWords('NOT_SHARED', 'studio-mac')).toBe('Not shared on studio-mac');
  expect(readWords('GONE', 'studio-mac')).toContain('no longer has');
  expect(readWords('UNAVAILABLE', 'studio-mac')).toContain('cannot read');
});

it('an empty title has words, and sessions group by node name', () => {
  expect(sessionTitle(aReference({ title: '  ' }))).toBe('Untitled session');
  const groups = byNode([aReference(), aReference({ id: 'ref-2', deviceId: 'dev-2' }), aReference({ id: 'ref-3' })], NODES);
  expect(groups.map((group) => [group.name, group.references.length])).toEqual([['pop-os', 1], ['studio-mac', 2]]);
});
