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
