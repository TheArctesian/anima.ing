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

test('unknown language keys and oversized blocks stay plain', async () => {
  for (const name of ['unknown', '__proto__', 'constructor', '../ts']) expect(await highlight('hello', name)).toBeNull();
  expect(await highlight('x'.repeat(2001), 'ts')).toBeNull();
  expect(await highlight('x\n'.repeat(1201), 'js')).toBeNull();
});
