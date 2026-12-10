import { expect, it } from 'vitest';
import { hunkContexts } from './hunk-context';
import { promptWithContext } from '../../composer/context/context';
import { readPatch } from './patch';

it('keeps one exact hunk and encloses its text in a fence it cannot close', () => {
  const raw = ['@@ -1,2 +1,2 @@', ' context', '-before', '+```', '\\ No newline at end of file'];
  const text = [...raw, '@@ -8 +8 @@', '-other old line', '+other new line'].join('\n');
  const hunk = hunkContexts(text, readPatch(text)).get(0);
  expect(hunk).toBe(raw.join('\n'));
  expect(promptWithContext('', [{ id: 1, source: {
    kind: 'diff-hunk', sourceThread: 'fixture-thread', scope: 'turn', turn: 5, path: 'src/file.ts', hunk: raw[0] ?? '', text: hunk ?? '',
  } }])).toBe(['"Diff hunk · src/file.ts" (turn 5)', '````diff', ...raw, '````'].join('\n'));
});

it('withholds a partial or oversized hunk', () => {
  const text = '@@ -1 +1 @@\n-old\n+new';
  const patch = readPatch(text);
  const oversize = '@@ -1 +1 @@\n-old\n+' + 'x'.repeat(4000);
  expect(hunkContexts(text, { ...patch, more: 1 }).size).toBe(0);
  expect(hunkContexts(text, patch).has(1)).toBe(false);
  expect(hunkContexts(oversize, readPatch(oversize)).size).toBe(0);
});

it('omits the next Git section from a type-change hunk', () => {
  const old = ['@@ -1 +0,0 @@', '-destination', '\\ No newline at end of file'];
  const text = [
    'diff --git a/shape b/shape', 'deleted file mode 120000', '--- a/shape', '+++ /dev/null',
    ...old,
    'diff --git a/shape b/shape', 'new file mode 100644', '--- /dev/null', '+++ b/shape',
    '@@ -0,0 +1 @@', '+replacement',
  ].join('\n');
  const hunks = hunkContexts(text, readPatch(text));
  expect(hunks.get(0)).toBe(old.join('\n'));
  expect(hunks.get(3)).toBe('@@ -0,0 +1 @@\n+replacement');
});
