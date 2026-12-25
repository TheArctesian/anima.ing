import { expect, test } from 'bun:test';
import { mkdtempSync, renameSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { browser, browserCases, engines, targets, validateCases } from '../../src/program/browser-list.ts';
import { loadBrowser, publishBrowser } from '../../src/program/browser-runtime.ts';

const sha = 'a'.repeat(40);
const file = 'acceptance/layout-shift.spec.ts';
const spec = { path: browser + file, kind: 'browser', id: 'loop', title: 'name', line: 84, dynamic: true, fingerprint: 'current' };
const catalogue = [spec, { ...spec, id: 'other', line: 91, dynamic: false }];
const reports = engines.map(projectName => ({
  errors: [], suites: [{ title: file, specs: [], suites: [{ title: 'group', specs: [{
    id: projectName + '-id', title: 'layout', file, line: 84, tests: [{ projectName, results: [], expectedStatus: 'passed' }],
  }] }] }],
}));
const cases = engines.flatMap((project, index) => browserCases(reports[index], catalogue, project));

function isolated(run: (root: string) => void) {
  const root = mkdtempSync(join(tmpdir(), 'browser-runtime-'));
  try { run(root); }
  finally { rmSync(root, { recursive: true }); }
}

test('lists dynamic lines only and keeps runtime skips on the backlog', () => isolated(root => {
  expect(targets(catalogue)).toEqual([file + ':84']);
  expect(cases[0].titles).toEqual([file, 'group', 'layout']);
  publishBrowser(root, sha, cases, catalogue);
  const result = loadBrowser(root, sha, catalogue);
  expect(result.status).toBe('ready');
  expect([...result.eligible.keys()]).toEqual(['browser:chromium:chromium-id']);
  expect([...result.represented]).toEqual(['loop']);
  expect(result.backlog.map(row => row.id)).toEqual(['browser:webkit:webkit-id', 'browser:firefox:firefox-id']);
  expect(loadBrowser(root, sha, [{ ...spec, fingerprint: 'changed' }]).eligible).not.toEqual(result.eligible);
}));

test('distinguishes explicit skips and newly unrepresented declarations', () => isolated(root => {
  const path = browser + 'other.spec.ts';
  const other = { ...spec, path };
  const rows = cases.map(item => ({ ...item, path, titles: ['other.spec.ts', 'layout'],
    expectedStatus: item.project === 'firefox' ? 'skipped' : 'passed' }));
  publishBrowser(root, sha, rows, [other]);
  const result = loadBrowser(root, sha, [other, { ...spec, id: 'missing' }]);
  expect(result.eligible.size).toBe(2);
  expect(result.backlog.map(row => row.id)).toEqual(['browser:firefox:firefox-id', 'missing']);
}));

test('rejects ambiguous, duplicate, partial and unrelated project reports', () => {
  expect(() => browserCases(reports[0], catalogue, 'webkit')).toThrow();
  expect(() => browserCases(reports[0], [spec, spec], 'chromium')).toThrow();
  expect(() => browserCases({ ...reports[0], errors: ['failed'] }, catalogue, 'chromium')).toThrow();
  expect(() => targets([{ ...spec, path: browser + '../bad.spec.ts' }])).toThrow();
  expect(() => validateCases(cases.slice(1), catalogue)).toThrow();
  expect(() => validateCases([...cases, cases[0]], catalogue)).toThrow();
  for (const change of [{ line: 91 }, { declarationId: 'bad' }, { titles: [file, 'another'] }, { path: '../bad.spec.ts' }]) {
    expect(() => validateCases([{ ...cases[0], ...change }, ...cases.slice(1)], catalogue)).toThrow();
  }
});

test('never reads through links or credits stale and malformed inventories', () => isolated(root => {
  expect(loadBrowser(root, sha, catalogue).status).toBe('missing');
  const { folder } = publishBrowser(root, sha, cases, catalogue);
  expect(loadBrowser(root, sha, [{ ...spec, line: 90 }]).status).toBe('invalid');
  const path = join(folder, 'cases.json');
  renameSync(path, path + '.old');
  symlinkSync(path + '.old', path);
  expect(loadBrowser(root, sha, catalogue).status).toBe('invalid');
  publishBrowser(root, sha, cases, catalogue);
  writeFileSync(path, '{');
  expect(loadBrowser(root, sha, catalogue).eligible.size).toBe(0);
  expect(loadBrowser(root, '../' + sha, catalogue).status).toBe('invalid');
}));
