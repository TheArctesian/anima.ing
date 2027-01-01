import { expect, test } from 'bun:test';
import { componentTargets } from '../../src/coverage/component/targets.ts';
import { namedScenarios } from '../../src/coverage/scenarios.ts';

const root = 'apps/client/src/lib/';
const path = root + 'demo.test.ts';
const a = root + 'A.svelte';
const b = root + 'B.svelte';
function eligible(source: string) {
  const text = `import { describe, it } from 'vitest';
    import { mount as show } from 'svelte';
    import A from './A.svelte';
    import B from './B.svelte';
    ${source}`;
  const tree = { blobs: new Map([[path, text], [a, 'A'], [b, 'B']]), sha: 'demo', read: () => text };
  const catalogue = namedScenarios([path], tree.read);
  const targets = componentTargets(tree, catalogue, {});
  return catalogue.map(row => [...(targets.get(row.id) ?? [])]);
}

test('two cases on the same line cannot claim the other mounted component', () => {
  expect(eligible("it('a', () => show(A)); it('b', () => show(B));")).toEqual([[a], [b]]);
});

test('only an invoked helper in the specific suite contributes mounts', () => {
  expect(eligible(`
    function first() { show(A); }
    const second = () => show(B);
    describe('first', () => { it('renders', () => { first(); }); });
    describe('second', () => { it('renders', () => { second(); }); });
  `)).toEqual([[a], [b]]);
});

test('absent, conditional, nested and shadowed calls grant no targets', () => {
  expect(eligible(`
    it('empty', () => {});
    it('conditional', () => { if (false) show(A); });
    it('optional', () => { false && show(A); });
    it('unused', () => { const unused = () => show(A); });
    it('shadow', () => { const show = () => {}; show(A); });
    it('wrong view', () => { const A = B; show(A); });
    it('parameter', show => { show(B); });
    it('fake', () => { mount(A); });
  `)).toEqual(Array.from({ length: 8 }, () => []));
});

test('reject ambiguous duplicate titles even when mounts differ', () => {
  expect(eligible("it('same', () => show(A)); it('same', () => show(B));")).toEqual([[], []]);
});

test('a setup loop cannot claim a conditional mount and a terminating helper does not reach later mounts', () => {
  expect(eligible(`
    function first() { for (const item of []) show(B); show(A<Entry>); }
    function second() { if (done) return; show(B); }
    it('runs', () => { first(); });
    it('maybe', () => { second(); });
  `)).toEqual([[a], []]);
});

test('generator callbacks, detached async helpers and overwritten functions cannot imply rendering', () => {
  expect(eligible(`
    async function later() { await wait(); show(A); }
    function changed() { show(B); }
    changed = () => {};
    it('detached', () => { later(); });
    it('reassigned', () => { changed(); });
    it('never entered', function* () { show(B); });
    it('waited', async () => { await later(); });
  `)).toEqual([[], [], [], [a]]);
});

test('logical assignment invalidates a previously callable helper', () => {
  expect(eligible("function via(){show(A)} via &&= () => {}; it('changed', () => via());")).toEqual([[]]);
});

test('mocking Svelte invalidates all mount calls even with an alias', () => {
  expect(eligible("import {vi} from 'vitest'; vi.mock('svelte', () => ({mount: () => ({})})); it('fake', () => show(A));")).toEqual([[]]);
});

test('mocking a view invalidates its mount but keeps independent real imports', () => {
  expect(eligible(`
    import {vi} from 'vitest';
    vi.mock('./A.svelte', () => ({default: () => {}}));
    it('fake', () => show(A)); it('real', () => show(B));
  `)).toEqual([[], [b]]);
});

test('dynamic and imported module mocks cannot authorize synthetic mounts', () => {
  expect(eligible("vi.doMock(import('./A.svelte')); it('mock', () => show(A));")).toEqual([[]]);
  expect(eligible("vi['mock'](unknown); it('unknown', () => show(A));")).toEqual([[]]);
  expect(eligible("vi.spyOn(runtime, 'mount'); it('spy', () => show(A));")).toEqual([[]]);
  expect(eligible("vi.mock('motion'); it('real', () => show(A));")).toEqual([[a]]);
});

test('mount spies reject unresolved keys and indirect mock methods', () => {
  const mount = "it('renders', () => show(A));";
  for (const source of [
    "vi.spyOn(runtime, ('mount' satisfies string));",
    "const key = 'mount'; vi.spyOn(runtime, key);",
    "vi.spyOn(runtime, getKey());",
    "vi.spyOn(view, 'default');",
    "const spy = vi['spyOn']; spy(runtime, 'mount');",
    "const { mock: swap } = vi; swap('./A.svelte');",
    "vi[method]('./A.svelte');",
    "import { vi as tools } from 'vitest'; tools[method]('./A.svelte');",
    "import { vi as tools } from 'vitest'; const via = tools; const swap = via[key]; swap('svelte');",
    "const replace = vi.mock.bind(vi); replace('svelte');",
  ]) expect(eligible(source + mount)).toEqual([[]]);
  expect(eligible("expect(fn.mock.calls).toEqual([]);" + mount)).toEqual([[a]]);
  expect(eligible("vi.spyOn(console, 'warn' as const);" + mount)).toEqual([[a]]);
});
