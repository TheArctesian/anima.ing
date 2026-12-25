import { test, expect } from 'bun:test';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { atRevision, exclusive } from '../../src/coverage/revision.ts';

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
