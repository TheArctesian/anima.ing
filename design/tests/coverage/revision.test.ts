import { createHash } from 'node:crypto';
import { test, expect } from 'bun:test';
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { atRevision, exclusive, ledger, manifestIds, sourceBatch } from '../../src/coverage/revision.ts';

function isolated(run: (path: string) => void) {
  const root = mkdtempSync(join(tmpdir(), 'ds-fixture-'));
  try {
    execFileSync('git', ['init', '-q', root]);
    run(root);
  } finally {
    rmSync(root, { recursive: true });
  }
}

test('read the committed tree, including UTF-8 byte lengths, without executing source', () => isolated(root => {
  const git = (...args: string[]) => execFileSync('git', args, { cwd: root });
  const page = join(root, 'sample.svelte');
  const source = '<h2>Écran 画面</h2>';
  writeFileSync(page, source);
  writeFileSync(join(root, 'other.ts'), "throw new Error('do not run');");
  git('add', 'sample.svelte', 'other.ts');
  git('-c','user.name=Fixture','-c','user.email=fixture@example.invalid','-c','commit.gpgsign=false','commit','-qm','fixture');
  writeFileSync(page, 'working tree');
  atRevision(root, 'HEAD', tree => {
    expect(tree.read('sample.svelte')).toBe(source);
    expect(tree.read('other.ts')).toContain('throw');
    expect(() => tree.read('unknown')).toThrow();
  });
}));

test('an overlapping scan cannot start, and failure releases the lease', () => isolated(root => {
  expect(() => exclusive(root, () => exclusive(root, () => 0))).toThrow();
  expect(exclusive(root, () => 1)).toBe(1);
}));

test('ledger pins committed artifacts and refuses working edits', () => isolated(root => {
  const path = 'design/coverage/artifacts/';
  const digest = 'a'.repeat(64);
  mkdirSync(join(root, path), { recursive: true });
  const fixture = join(root, path, digest);
  writeFileSync(fixture, 'image');
  const git = (...args: string[]) => execFileSync('git', args, { cwd: root });
  git('add', path);
  git('-c','user.name=Fixture','-c','user.email=fixture@example.invalid','-c','commit.gpgsign=false','commit','-qm','artifact');
  const proof = ledger(root);
  writeFileSync(fixture, 'replacement');
  expect(proof.artifacts(digest)?.toString()).toBe('image');
  expect(proof.artifacts('../anything')).toBeUndefined();
  expect(() => ledger(root)).toThrow('Commit scanner');
}));

test('a truncated source batch is discarded and recovered only from complete smaller reads', () => {
  const ids = Array.from({ length: 65 }, (_, i) => i.toString(16).padStart(40, '0'));
  const calls: number[] = [];
  const result = sourceBatch(ids, keys => {
    calls.push(keys.length);
    if (keys.length > 32) return Buffer.from(keys[0] + ' blob 1\nx\n');
    return Buffer.from(keys.map(id => id + ' blob 3\n画\n').join(''));
  });
  expect(calls).toEqual([65, 32, 32, 1]);
  expect(result).toEqual(ids.map(() => '画'));
  expect(() => sourceBatch(ids, () => Buffer.alloc(0))).toThrow('Incomplete');
});

test('reject missing or malformed separators, wrong objects and trailing bytes', () => {
  const read = (raw: string) => sourceBatch(['abc'], () => Buffer.from(raw));
  expect(() => read('abc blob 1\nx')).toThrow('Incomplete');
  expect(() => read('abc blob 1\nx!')).toThrow('delimiter');
  expect(() => read('def blob 1\nx\n')).toThrow('header');
  expect(() => read('abc blob 0\n\n!')).toThrow('Trailing');
});

test('batching committed manifests preserves bytes, rejects unknown paths and leaves large objects readable', () => isolated(root => {
  const folder = join(root, 'design/coverage/artifacts');
  mkdirSync(folder, { recursive: true });
  const small = 'b'.repeat(64);
  const large = 'c'.repeat(64);
  const bytes = Buffer.from([0, 255, 10, 45, 128]);
  writeFileSync(join(folder, small), bytes);
  writeFileSync(join(folder, large), Buffer.alloc(70_000, 42));
  const git = (...args: string[]) => execFileSync('git', args, { cwd: root });
  git('add', 'design');
  git('-c','user.name=Fixture','-c','user.email=fixture@example.invalid','-c','commit.gpgsign=false','commit','-qm','batch');
  const proof = ledger(root);
  proof.preload([]);
  proof.preload([small, small, large, '../other', 'd'.repeat(64)]);
  writeFileSync(join(folder, small), 'uncommitted');
  expect(proof.artifacts(small)).toEqual(bytes);
  expect(proof.artifacts(large)?.length).toBe(70_000);
  expect(proof.artifacts('d'.repeat(64))).toBeUndefined();
  expect(proof.artifacts('../other')).toBeUndefined();
}));

test('review history preserves index order and rejects missing, duplicated or modified batches', () => isolated(root => {
  const folder = join(root, 'design/coverage');
  mkdirSync(join(folder, 'history'), { recursive: true });
  const git = (...args: string[]) => execFileSync('git', args, { cwd: root });
  const commit = () => {
    git('add', 'design');
    git('-c','user.name=Fixture','-c','user.email=fixture@example.invalid','-c','commit.gpgsign=false','commit','-qm','history');
    return () => ledger(root).read('reviews.json');
  };
  writeFileSync(join(folder, 'reviews.json'), '["active"]');
  expect(commit()()).toEqual(['active']);
  const hashes = ['one', 'two'].map(value => {
    const bytes = JSON.stringify([value]) + '\n';
    const key = createHash('sha256').update(bytes).digest('hex');
    writeFileSync(join(folder, 'history', key + '.json'), bytes);
    return key;
  }).sort().reverse();
  const index = join(folder, 'review-history.json');
  expect(commit()).toThrow('Incomplete');
  writeFileSync(index, JSON.stringify([hashes[0], hashes[0]]));
  expect(commit()).toThrow('duplicate');
  writeFileSync(index, JSON.stringify([hashes[0], 'a'.repeat(64)]));
  expect(commit()).toThrow('Missing review history');
  writeFileSync(index, JSON.stringify(hashes));
  const first = createHash('sha256').update('["one"]\n').digest('hex');
  const expected = hashes[0] === first ? ['one', 'two'] : ['two', 'one'];
  expect(commit()()).toEqual([...expected, 'active']);
  writeFileSync(join(folder, 'history', hashes[0] + '.json'), '["replacement"]');
  expect(commit()).toThrow('Corrupt review history');
}));

test('manifest size reads discard incomplete groups, preserve order and require a final newline', () => {
  const ids = Array.from({ length: 257 }, (_, i) => i.toString(16));
  const result = manifestIds(ids, keys => {
    expect(keys.length).toBeLessThanOrEqual(128);
    if (keys.length > 64) return keys[0] + ' blob 1\n';
    return keys.map(id => id + ' blob ' + (id === '0' ? '65537' : '65536') + '\n').join('');
  });
  expect(result).toEqual(ids.slice(1));
  expect(() => manifestIds(['a'], () => 'a blob 6553')).toThrow('Incomplete');
  expect(() => manifestIds(['a', 'b'], () => '')).toThrow('Incomplete');
  expect(() => manifestIds(['a'], () => 'b blob 10\n')).toThrow('Unexpected');
  expect(() => manifestIds(['a'], () => 'a blob 10\nb blob 1\n')).toThrow('Extra');
});
