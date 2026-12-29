import { expect, test } from 'bun:test';
import { assess, backlog, phase, type Review } from '../../src/coverage/register.ts';

const surface = { path: 'apps/client/src/lib/nav/Nav.svelte', kind: 'component', blob: 'a', fingerprint: 'b' };
const record: Review = {
  path: surface.path, commit: 'current', owner: 'DS-03', trigger: 'Open Settings', platform: 'web',
  configurations: ['dark'], fingerprint: surface.fingerprint,
  bindings: [{scenario: 'nav', blob: 'v1', steps: 'Open main navigation'}],
  capability: 'signed in', states: ['expanded', 'collapsed'], exclusions: [],
  cases: [{ state: 'expanded', configuration: 'dark', expected: 'names visible', scenario: 'nav' }],
};
const inventory = { sha: 'current', scenarios: new Map([['nav', 'v1']]), records: [record] };

test('new or stale surfaces queue separate checks and partial cases never imply design approval', () => {
  const row = { ...surface, phase: phase(surface.path), ...assess(surface, { ...inventory, sha: 'new' }) };
  expect(backlog([row]).map(job => job.measure)).toEqual(['discovery','scenarios','design','regression']);
  expect(row.phase).toBe('DS-03');
  expect(assess(surface, inventory).gaps).toEqual(['collapsed / dark']);
  const covered = assess(surface, { ...inventory, records: [{ ...record, states: ['expanded'] }] });
  expect(covered).toMatchObject({ discovery: true, scenarios: true, design: false, regression: false });
});

test('a removed scenario reopens coverage even if a previous review exists', () => {
  expect(assess(surface, { ...inventory, scenarios: new Map() }).gaps).toEqual(['expanded / dark', 'collapsed / dark']);
});

test('every state and configuration needs a bound, current scenario', () => {
  const both = { ...record, states: ['expanded'], configurations: ['light','dark'] };
  expect(assess(surface, { ...inventory, records: [both] }).gaps).toEqual(['expanded / light']);
  expect(assess(surface, { ...inventory, scenarios: new Map([['nav', 'v2']]) }).gaps).toHaveLength(2);
  expect(() => assess(surface, { ...inventory, records: [record, record] })).toThrow('Conflicting');
});

test('explicit revalidation never overrides a changed dependency', () => {
  const updated = { ...record, revalidated: { sha: 'new', reviewer: 'owner', evidence: 'comparison' } };
  const next = { ...inventory, sha: 'new', records: [updated] };
  expect(assess(surface, next).discovery).toBe(true);
  expect(assess({ ...surface, fingerprint: 'changed' }, next).discovery).toBe(false);
});
