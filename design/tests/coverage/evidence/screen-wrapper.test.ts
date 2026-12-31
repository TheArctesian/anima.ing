import { expect, test } from 'bun:test';
import { readFileSync } from 'node:fs';
import { componentTargets } from '../../../src/coverage/component/targets.ts';
import { namedScenarios } from '../../../src/coverage/scenarios.ts';

const lib = 'apps/client/src/lib/';
const path = lib + 'code/mobile/bots/demo.test.ts';
const view = lib + 'code/mobile/bots/Bots.svelte';
const wrapper = lib + 'code/screen.fixture.ts';
const actual = readFileSync(new URL('../../../../' + wrapper, import.meta.url), 'utf8');

function eligible(body: string, source = actual, specifier = '$lib/code/screen.fixture', collision = false) {
  const text = `import { it, vi } from 'vitest';
    import { useScreen } from '${specifier}';
    import Bots from './Bots.svelte';
    const show = useScreen();
    ${body}`;
  const blobs = new Map([[path, text], [view, 'component'], [wrapper, source]]);
  if (collision) blobs.set(lib + 'code/screen.fixture.js', 'fake');
  const tree = { blobs, sha: 'demo', read: (p: string) => blobs.get(p) ?? '' };
  const catalogue = namedScenarios([path], tree.read);
  const targets = componentTargets(tree, catalogue, { [path]: [view, wrapper] });
  return catalogue.map(row => [...(targets.get(row.id) ?? [])]);
}

const mount = "it('renders', () => show(Bots, {}));";

test('only uses of the reviewed screen factory can claim their mounted view', () => {
  expect(eligible(mount)).toEqual([[view]]);
  expect(eligible("function open() { show(Bots, {}); } it('runs', () => open()); it('idle', () => {});",
    actual, '../../screen.fixture')).toEqual([[view], []]);
});

test('a shadow, fake source, alternate module or spy cannot claim a wrapper mount', () => {
  expect(eligible("it('shadow', () => { const show = () => {}; show(Bots, {}); });")).toEqual([[]]);
  expect(eligible(mount, actual.replace('mount(screen, { target, props })', '{}'))).toEqual([[]]);
  expect(eligible(mount, actual, './other')).toEqual([[]]);
  expect(eligible(mount, actual, '../../screen.fixture', true)).toEqual([[]]);
  expect(eligible("vi.spyOn(runtime, 'useScreen');" + mount)).toEqual([[]]);
  expect(eligible("vi.mock('../../screen.fixture');" + mount)).toEqual([[]]);
  expect(eligible("vi.mock('svelte');" + mount)).toEqual([[]]);
  expect(eligible("vi.mock('./Bots.svelte');" + mount)).toEqual([[]]);
});

test('screen spies cannot hide behind type assertions, aliases or unknown keys', () => {
  for (const source of [
    "vi.spyOn(runtime, 'useScreen' as const);",
    "const key = 'useScreen'; vi.spyOn(runtime, key);",
    "vi.spyOn(runtime, keyFromSetup());",
    "const intercept = vi.spyOn; intercept(runtime, 'useScreen');",
    "const { spyOn: intercept } = vi; intercept(runtime, 'useScreen');",
    "vi[operation](runtime, 'useScreen');",
    "const substitute = vi.doMock; substitute('../../screen.fixture');",
    "vi['mock' as const]('../../screen.fixture');",
  ]) expect(eligible(source + mount)).toEqual([[]]);
  expect(eligible("const key = 'reset' as const; vi.spyOn(runtime, key);" + mount)).toEqual([[view]]);
});
