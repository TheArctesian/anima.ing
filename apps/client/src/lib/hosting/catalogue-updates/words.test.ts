import { expect, it } from 'vitest';
import type { CatalogueApplication } from './api';
import { diffLines, offer, standing } from './words';

const UPDATE = { version: '1.23.0', revision: 1, notes: [], changes: [] };
const installed = (changes: Partial<CatalogueApplication>): CatalogueApplication => ({
  applicationId: 'app-1', entryId: 'dawarich', name: 'Dawarich', version: '1.22.0', revision: 1, state: 'UP_TO_DATE',
  deprecated: null, update: null, ...changes,
});

it('H317: an offered update names its version, and its revision when the version stays', () => {
  expect(offer(installed({ state: 'UPDATE', update: UPDATE }))).toBe('Update to 1.23.0');
  expect(offer(installed({ state: 'UPDATE', version: '1.23.0', update: { ...UPDATE, revision: 2 } }))).toBe('Update to 1.23.0 (revision 2)');
  expect(offer(installed({ state: 'SKIPPED', update: UPDATE }))).toBeNull();
  expect(offer(installed({}))).toBeNull();
});

it('H317: an ignored update, a deprecated entry and an entry that left the catalogue each have one short line', () => {
  expect(standing(installed({ state: 'SKIPPED', update: UPDATE }))).toBe('1.23.0 ignored');
  expect(standing(installed({ deprecated: { note: 'The project stopped.', replacement: null } }))).toBe('Deprecated: The project stopped.');
  expect(standing(installed({ state: 'LEFT_CATALOGUE' }))).toBe('No longer in the catalogue. It keeps running, with no updates.');
  expect(standing(installed({}))).toBe('');
});

it('H320: the lines of a diff are the two file names, the hunks, and the added, removed and kept lines', () => {
  const diff = '--- installed/compose.yaml\n+++ offered/compose.yaml\n@@ -1,2 +1,2 @@\n services:\n---- a\n+b\n';
  expect(diffLines(diff).map((line) => line.kind)).toEqual(['file', 'file', 'hunk', 'same', 'removed', 'added']);
  expect(diffLines(diff)[4]?.text).toBe('---- a');
});
