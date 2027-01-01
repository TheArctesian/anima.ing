import { componentTargets } from '../../src/coverage/component/targets.ts';
import { expect, test } from 'bun:test';
import { impact } from '../../src/coverage/impact.ts';
import { assess } from '../../src/coverage/register.ts';
import { namedScenarios } from '../../src/coverage/scenarios.ts';

const path = 'apps/client/src/lib/example.test.ts';
const header = "import { describe, it, test } from 'vitest'; import View from './View.svelte';\n";
const scan = (body: string) => namedScenarios([path], () => header + body);

test('literal component declarations keep their suite, location and distinct kind', () => {
  const rows = scan("describe('retry', () => { it('focus', () => {}); }); test('cancel', async () => {});");
  expect(rows.map(row => [row.kind, row.line, row.title])).toEqual([
    ['component', 2, 'retry > focus'], ['component', 2, 'cancel'],
  ]);
  expect(rows[0].id).toStartWith('component:');
});

test('component discovery excludes unrelated tests, skipped suites and nested calls', () => {
  expect(scan("describe.skip('suite', () => { it('hidden', () => {}); }); it.skip('x', () => {});")).toEqual([]);
  expect(scan("function unused() { it('hidden', () => {}); } it('dynamic', () => { if (off) return; });"))
    .toMatchObject([{ title: 'dynamic', dynamic: true }]);
  expect(namedScenarios([path], () => "import { it } from 'vitest'; it('unit', () => {});")).toEqual([]);
  expect(namedScenarios([path], () => "import View from './View.svelte'; test('foreign', () => {});")).toEqual([]);
});

test('getter returns do not end a test, but early exits and skip calls gate it', () => {
  const cases = scan(`
    it('footer', () => { mount(View, { get value() { return 1; } }); });
    it('optional', context => { if (missing) context.skip(); });
    it('bail', () => { if (missing) return; });
  `);
  expect(cases.map(row => row.dynamic)).toEqual([false, true, true]);
});

test('client test fixtures expose literal component scenarios and exclude skipped tests and plain units', () => {
  const fixture = 'apps/client/tests/mac-profiles/profiles.test.ts';
  const body = header + "it('offline', () => { mount(View); }); it.skip('disabled', () => {});";
  const rows = namedScenarios([fixture], () => body);
  expect(rows).toMatchObject([{ kind: 'component', title: 'offline', dynamic: false }]);
  expect(namedScenarios([fixture], () => "import { it } from 'vitest'; it('math', () => {});")).toEqual([]);
  expect(namedScenarios(['apps/client/tests/mac-profiles/self-test.ts'], () => body)).toEqual([]);
});

test('a current record cannot reuse a component binding after an imported fixture changes', () => {
  const view = 'apps/client/src/lib/View.svelte';
  const input = 'apps/client/src/lib/data.ts';
  const source = header + "import './data'; it('ready', () => {});";
  const scenario = scan("import './data'; it('ready', () => {});")[0].id;
  const configuration = 'Vitest component fixture';
  function signature(data: string) {
    const blobs = new Map([[path, source], [view, 'view'], [input, data]]);
    return impact({ blobs, sha: data, read: name => blobs.get(name) ?? '' }).fingerprint;
  }
  const first = signature('original');
  const surface = { path: view, blob: 'view', fingerprint: first(view) };
  const record = {
    ...surface, commit: 'current', owner: 'DS-01', platform: 'web', trigger: 'mount', capability: 'test',
    states: ['ready'], configurations: [configuration], exclusions: [],
    bindings: [{ scenario, blob: first(path), steps: 'mount' }],
    cases: [{ scenario, configuration, state: 'ready', expected: 'content' }],
  };
  const check = (sha: string, data: string) => assess(surface, {
    sha, records: [record], componentTargets: new Map([[scenario, new Set([view])]]), scenarios: new Map([[scenario, signature(data)(path)]]),
  });
  expect(check('current', 'original')).toMatchObject({ scenarios: true, design: false, regression: false });
  expect(check('new', 'original').scenarios).toBe(false);
  expect(check('current', 'changed')).toMatchObject({
    discovery: true, scenarios: false, gaps: ['ready / ' + configuration],
  });
});

test('fixture reachability follows runtime view imports without authorizing unrelated views or test setup', () => {
  const view = 'apps/client/src/lib/View.svelte';
  const child = 'apps/client/src/lib/sub/Child.svelte';
  const other = 'apps/client/src/lib/Other.svelte';
  const source = header + "import type Other from './Other.svelte'; import { mount } from 'svelte'; it('ready', () => { mount(View); });";
  const blobs = new Map([[path, source], [view, 'view'], [child, 'child'], [other, 'other']]);
  const tree = { blobs, sha: 'revision', read: (name: string) => blobs.get(name) ?? '' };
  const catalogue = namedScenarios([path], tree.read);
  const targets = componentTargets(tree, catalogue, { [path]: [view, other], [view]: [child] });
  expect(targets.get(catalogue[0].id)).toEqual(new Set([view, child]));
  expect(componentTargets(tree, [{ ...catalogue[0], dynamic: true }], {}).size).toBe(0);
});
