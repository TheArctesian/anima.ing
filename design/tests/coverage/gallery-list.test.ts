import { expect, test } from 'bun:test';
import { galleryCases } from '../../src/coverage/gallery-list.ts';

const root = 'apps/client/browser/gallery/';
const input = { id: 'settings', title: 'settings', kind: 'screen', path: root + 'screens-settings.ts', line: 28, dynamic: false };
const runner = { id: 'loop', title: 'file', kind: 'gallery', path: root + 'gallery.gallery.ts', line: 39, dynamic: true };
const project = { projectName: 'webkit', expectedStatus: 'passed', results: [] as unknown[] };
const spec = { id: 'case-1', title: '01-settings.png', file: 'gallery.gallery.ts', line: 39, tests: [project] };

function listing(...specs: (typeof spec)[]) {
  return { errors: [], suites: [{ title: 'gallery.gallery.ts', specs: [], suites: [{ title: 'wide-dark', specs }] }] };
}

test('links the actual Playwright ID, suite, declaration and screen without reporting a pass', () => {
  const other = { ...input, path: root + 'code/code.gallery.ts' };
  const listed = galleryCases(listing(spec), [runner, input, other]);
  expect(listed).toEqual([{
    id: 'case-1', project: 'webkit', titles: ['gallery.gallery.ts', 'wide-dark', '01-settings.png'],
    path: runner.path, line: 39, declarationId: 'loop', screenId: 'settings', expectedStatus: 'passed',
  }]);
});

test('keeps gated cases visible and ambiguous or unrecognized sources unlinked', () => {
  const skipped = { ...spec, tests: [{ ...project, expectedStatus: 'skipped' }] };
  const unknown = { ...spec, id: 'case-2', file: 'elsewhere/feature.gallery.ts' };
  const duplicate = { ...input, id: 'other', path: root + 'screens-other.ts' };
  const listed = galleryCases(listing(skipped, unknown), [input, duplicate, runner]);
  expect(listed[0]).toMatchObject({ expectedStatus: 'skipped', declarationId: 'loop', screenId: null });
  expect(listed[1]).toMatchObject({ declarationId: null, screenId: null });
});

test('rejects errors, duplicates, empty reports, execution results and unexpected projects', () => {
  expect(() => galleryCases({ ...listing(spec), errors: ['broken'] }, [])).toThrow();
  expect(() => galleryCases(listing(spec, spec), [])).toThrow();
  expect(() => galleryCases(listing(), [])).toThrow();
  expect(() => galleryCases(listing({ ...spec, tests: [project, project] }), [])).toThrow();
  const other = { ...spec, id: 'case-2', tests: [{ ...project, projectName: 'firefox' }] };
  expect(() => galleryCases(listing(spec, other), [])).toThrow();
  const ran = { ...spec, tests: [{ ...project, results: [{ status: 'passed' }] }] };
  expect(() => galleryCases(listing(ran), [])).toThrow();
});
