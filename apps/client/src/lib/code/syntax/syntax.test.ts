import { expect, test } from 'vitest';
import { highlight } from './highlight';
import { isPatch, patchLines } from './patch';

test('distinguishes file headers, hunks and signed source, preserving whitespace', () => {
  const source = '--- a/file\n+++ b/file\n@@ -1 +1 @@\n--- old\n+++ new\n  unchanged\n';
  const lines = patchLines(source);
  expect(lines.map(row => row.kind)).toEqual(['file', 'file', 'hunk', 'removed', 'added', '', '']);
  expect(lines.map(row => row.content).join('\n')).toBe(source);
  expect(isPatch(source, '')).toBe(true);
  expect(isPatch('-1 + 2', '')).toBe(false);
  expect(isPatch('+hello', 'PATCH')).toBe(true);
});

test('aliases and multiple grammars preserve all source text', async () => {
  for (const [lang, text] of [['ts', 'const value = "<button>";\n\nexport default value;'], ['py', 'def say():\n  return "Hi"'], ['rs', 'fn main() {}']] as const) {
    const lines = await highlight(text, lang);
    expect(lines?.map(line => line.map(token => token.content).join('')).join('\n')).toBe(text);
    expect(new Set(lines?.flat().map(token => token.color)).size).toBeGreaterThan(1);
  }
});

test('known descriptor fallbacks use JSON colours without changing incomplete source', async () => {
  const source = '{"fallback":"<button>text</button>","values":[12,';
  const tokens = await highlight(source, 'json');
  expect(tokens?.flat().map(token => token.content).join('')).toBe(source);
  expect(new Set(tokens?.flat().map(token => token.color)).size).toBeGreaterThan(1);
  for (const label of ['anima-chart-v1', 'anima-compare-v1', 'anima-image-v1', 'anima-gallery-v1']) {
    expect(await highlight(source, label)).toEqual(tokens);
  }
  expect(await highlight(source, 'anima-chart-v2')).toBeNull();
  expect(await highlight('x'.repeat(2001), 'anima-image-v1')).toBeNull();
});

test('unknown language keys and oversized blocks stay plain', async () => {
  for (const name of ['unknown', '__proto__', 'constructor', '../ts']) expect(await highlight('hello', name)).toBeNull();
  expect(await highlight('x'.repeat(2001), 'ts')).toBeNull();
  expect(await highlight('x\n'.repeat(1201), 'js')).toBeNull();
});

test('resumes file headers only after both hunk ranges end, even without git separators', () => {
  const marker = '\\ No newline at end of file';
  const rows = [
    '--- a/one', '+++ b/one', '@@ -8,2 +8,2 @@ function demo', ' \t', '--- literal', marker, '+++ literal', marker,
    '--- /dev/null', '+++ b/two', '@@ -0,0 +1 @@', '+  text  ',
    '--- a/three', '+++ /dev/null', '@@ -1 +0,0 @@', '-\t', marker,
    '--- a/four', '+++ b/four', '@@ -1 +1 @@', '-before', '+after',
  ];
  const source = rows.join('\r\n');
  const lines = patchLines(source);
  expect(lines.map(row => row.kind)).toEqual([
    'file', 'file', 'hunk', '', 'removed', '', 'added', '',
    'file', 'file', 'hunk', 'added',
    'file', 'file', 'hunk', 'removed', '',
    'file', 'file', 'hunk', 'removed', 'added',
  ]);
  expect(lines.map(row => row.content).join('\n')).toBe(source);
});

test('keeps hunk signs literal across blank context and an empty range', () => {
  const source = ['@@ -1,2 +1,2 @@', '', '--- old', '+++ new', '--- a/file', '+++ b/file',
    '@@ -0,0 +0,0 @@', '--- a/next', '+++ b/next'].join('\n');
  expect(patchLines(source).map(row => row.kind)).toEqual([
    'hunk', '', 'removed', 'added', 'file', 'file', 'hunk', 'file', 'file',
  ]);
});

test('infers unlabeled patches after blank lines without trimming source lines', () => {
  const files = '--- a/cart.ts\n+++ b/cart.ts\n@@ -1 +1 @@\n-10\n+8';
  for (const header of [files, 'diff --git a/cart.ts b/cart.ts', '@@ -1 +1 @@']) {
    expect(isPatch('\n \t\r\n' + header, '')).toBe(true);
    expect(isPatch(' ' + header, '')).toBe(false);
    expect(isPatch('Example:\n' + header, '')).toBe(false);
    expect(isPatch('\n' + header, 'ts')).toBe(false);
  }
  expect(isPatch('\n-1 + 2', '')).toBe(false);
});
