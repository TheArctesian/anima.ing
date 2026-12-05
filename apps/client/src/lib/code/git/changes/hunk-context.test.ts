import { expect, it } from 'vitest';
import { draftHunk, shareableHunk } from './hunk-context';
import { readPatch } from './patch';

it('keeps one exact hunk and encloses its text in a fence it cannot close', () => {
  const raw = ['@@ -1,2 +1,2 @@', ' context', '-before', '+```', '\\ No newline at end of file'];
  const patch = readPatch([...raw, '@@ -8 +8 @@', '-other old line', '+other new line'].join('\n'));
  const hunk = shareableHunk(patch, 0);
  expect(hunk).toBe(raw.join('\n'));
  expect(draftHunk({ scope: 'turn', turn: 5 }, 'src/file.ts', hunk ?? '')).toBe(
    ['Diff from turn 5, "src/file.ts"', '````diff', ...raw, '````'].join('\n'),
  );
});

it('withholds a partial or oversized hunk', () => {
  const patch = readPatch('@@ -1 +1 @@\n-old\n+new');
  expect(shareableHunk({ ...patch, more: 1 }, 0)).toBeNull();
  expect(shareableHunk(patch, 1)).toBeNull();
  expect(shareableHunk(readPatch('@@ -1 +1 @@\n-old\n+' + 'x'.repeat(4000)), 0)).toBeNull();
});

it('omits the next Git section from a type-change hunk', () => {
  const old = ['@@ -1 +0,0 @@', '-destination', '\\ No newline at end of file'];
  const patch = readPatch([
    'diff --git a/shape b/shape', 'deleted file mode 120000', '--- a/shape', '+++ /dev/null',
    ...old,
    'diff --git a/shape b/shape', 'new file mode 100644', '--- /dev/null', '+++ b/shape',
    '@@ -0,0 +1 @@', '+replacement',
  ].join('\n'));
  expect(shareableHunk(patch, 0)).toBe(old.join('\n'));
  expect(shareableHunk(patch, 3)).toBe('@@ -0,0 +1 @@\n+replacement');
});
