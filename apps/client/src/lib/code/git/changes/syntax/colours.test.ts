import { expect, it } from 'vitest';
import { readPatch } from '../patch';
import { patchColours } from './colours';

it('isolates removed multiline comments from new source and from later hunks', async () => {
  const source = 'const active = 1;';
  const patch = ['@@ -1,2 +1 @@', '-/*', '-' + source, '+' + source, '@@ -40 +39,0 @@', '-' + source];
  const colours = await patchColours('dir.with.dots/Main.TS', readPatch(patch.join('\n')).lines, () => false);
  const inks = (i: number) => new Set(colours?.get(i)?.map(token => token.color));
  expect(inks(2).size).toBe(1);
  expect(inks(3).size).toBeGreaterThan(1);
  expect(inks(5)).toEqual(inks(3));
  expect(colours?.has(0)).toBe(false);
});

it('keeps oversized and unsupported files plain', async () => {
  const rows = readPatch('@@ -0,0 +1 @@\n+const n = 2;').lines;
  expect(await patchColours('plain.unknown', rows, () => false)).toBeUndefined();
  const oversized = Array.from({ length: 70 }, () => '+' + 'a'.repeat(1000)).join('\n');
  expect(await patchColours('main.ts', readPatch('@@ -0,0 +1,70 @@\n' + oversized).lines, () => false)).toBeUndefined();
});
