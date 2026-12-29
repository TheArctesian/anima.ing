import { expect, test } from 'bun:test';
import { mkdtempSync, readFileSync, renameSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { gallery, type GalleryCase } from '../../src/coverage/gallery-list.ts';
import { loadGallery, publishGallery } from '../../src/coverage/gallery-runtime.ts';

const sha = 'a'.repeat(40);
const runner = { id: 'loop', title: 'file', kind: 'gallery', path: gallery + 'gallery.gallery.ts', line: 39, dynamic: true, fingerprint: 'one' };
const input = { id: 'settings', title: 'settings', kind: 'screen', path: gallery + 'screens.ts', line: 7, dynamic: false, fingerprint: 'two' };
const catalogue = [runner, input];
const listed: GalleryCase = {
  id: 'case1', project: 'webkit', titles: ['gallery.gallery.ts', 'wide-dark', '01-settings.png'],
  path: runner.path, line: 39, declarationId: 'loop', screenId: 'settings', expectedStatus: 'passed',
};

function isolated(run: (root: string) => void) {
  const root = mkdtempSync(join(tmpdir(), 'gallery-runtime-'));
  try { run(root); }
  finally { rmSync(root, { recursive: true }); }
}

test('binds listed instances to both source fingerprints without granting approvals', () => isolated(root => {
  publishGallery(root, sha, [listed], catalogue);
  const first = loadGallery(root, sha, catalogue);
  expect(first.status).toBe('ready');
  expect(first.backlog).toEqual([]);
  expect([...first.represented]).toEqual(['loop', 'settings']);
  expect([...first.eligible.keys()]).toEqual(['playwright:webkit:case1']);
  for (const changed of catalogue) {
    const next = catalogue.map(row => row === changed ? { ...row, fingerprint: 'updated' } : row);
    expect(loadGallery(root, sha, next).eligible).not.toEqual(first.eligible);
  }
}));

test('keeps gated cases, unmapped sources and unknown declarations in the backlog', () => isolated(root => {
  const other = { ...input, id: 'other', title: 'other' };
  const unused = { ...runner, id: 'unused', line: 50 };
  const cases = [
    { ...listed, expectedStatus: 'skipped' },
    { ...listed, id: 'case2', screenId: other.id },
    { ...listed, id: 'case3', line: 40 },
    { ...listed, id: 'case4', expectedStatus: 'failed' },
  ];
  publishGallery(root, sha, cases, catalogue);
  const runtime = loadGallery(root, sha, [...catalogue, other, unused]);
  expect(runtime.status).toBe('ready');
  expect(runtime.eligible.size).toBe(0);
  expect(runtime.backlog.map(item => item.id)).toEqual(['case1', 'case2', 'case3', 'case4', 'other', 'unused']);
}));

test('does not trust stale, partial, malformed or duplicate inventories', () => isolated(root => {
  expect(loadGallery(root, sha, catalogue).status).toBe('missing');
  const { folder } = publishGallery(root, sha, [listed], catalogue);
  const file = join(folder, 'cases.json');
  const json = readFileSync(file, 'utf8');
  for (const raw of ['{', json.replace(sha, 'b'.repeat(40)), json.replace('passed', 'skipped')]) {
    writeFileSync(file, raw);
    expect(loadGallery(root, sha, catalogue).status).toBe('invalid');
  }
  for (const cases of [[listed, listed], [listed, { ...listed, id: 'case2', path: '../other.gallery.ts' }], []]) {
    publishGallery(root, sha, cases, catalogue);
    const runtime = loadGallery(root, sha, catalogue);
    expect(runtime.status).toBe('invalid');
    expect(runtime.eligible.size).toBe(0);
    expect(runtime.backlog.length).toBeGreaterThan(0);
  }
}));

test('rejects traversal and symlinks to valid files or folders', () => isolated(root => {
  const { folder } = publishGallery(root, sha, [listed], catalogue);
  expect(loadGallery(root, '../' + sha, catalogue).status).toBe('invalid');
  const file = join(folder, 'cases.json');
  renameSync(file, file + '.old');
  symlinkSync(file + '.old', file);
  expect(loadGallery(root, sha, catalogue).status).toBe('invalid');
  publishGallery(root, sha, [listed], catalogue);
  renameSync(folder, folder + '.old');
  symlinkSync(folder + '.old', folder);
  expect(loadGallery(root, sha, catalogue).status).toBe('invalid');
  expect(() => publishGallery(root, sha, [listed], catalogue)).toThrow();
}));
