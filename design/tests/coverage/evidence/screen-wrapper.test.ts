import { impact } from '../../../src/coverage/impact.ts';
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

function withSetup(setup: string, helper = '', specifier = '$lib/code/screen.fixture', via = "import './helper';") {
  const code = `import { it, vi } from 'vitest';
    import { useScreen } from '${specifier}';
    import * as runtime from '$lib/code/screen.fixture';
    import Bots from './Bots.svelte';
    import './setup';
    ${setup}
    const show = useScreen();
    ${mount}`;
  const base = lib + 'code/mobile/bots/';
  const blobs = new Map([[path, code], [view, 'component'], [wrapper, actual],
    [base + 'screen.fixture.ts', 'export const useScreen = () => () => {};'],
    [base + 'setup.ts', via], [base + 'helper.ts', helper]]);
  const tree = { blobs, sha: 'demo', read: (p: string) => blobs.get(p) ?? '' };
  const catalogue = namedScenarios([path], tree.read);
  const targets = componentTargets(tree, catalogue, impact(tree).graph);
  return catalogue.map(row => [...(targets.get(row.id) ?? [])]);
}

test('assignment destructuring cannot hide a spy or mock', () => {
  for (const source of [
    'let swap; ({spyOn:swap}=vi);', 'let swap; ({["spyOn"]:swap}=vi);',
    'let spyOn; ({spyOn}=vi); const swap=spyOn;', 'let swap; ({[method]:swap}=vi);',
  ]) expect(withSetup(source + "swap(runtime,'useScreen').mockReturnValue(()=>{});")).toEqual([[]]);
  expect(withSetup("let swap; ({mock:swap}=vi); swap('$lib/code/screen.fixture');")).toEqual([[]]);
  expect(withSetup('let n; ({count:n}=options);')).toEqual([[view]]);
});

test('the same-name import must resolve to the actual wrapper and resist namespace writes', () => {
  expect(withSetup('', '', './screen.fixture')).toEqual([[]]);
  expect(withSetup('runtime.useScreen=()=>()=>{};')).toEqual([[]]);
  expect(withSetup("Object.defineProperty(runtime,'useScreen',{value:()=>()=>{}});")).toEqual([[]]);
});

test('transitive setup mocks invalidate a factory without poisoning unrelated setup', () => {
  const imports = "import {vi} from 'vitest'; import * as runtime from '$lib/code/screen.fixture';";
  expect(withSetup('', imports + "vi.spyOn(runtime,'useScreen').mockReturnValue(()=>{});")).toEqual([[]]);
  expect(withSetup('', imports + "vi.mock('../../screen.fixture');")).toEqual([[]]);
  expect(withSetup('', imports + "vi.spyOn(console,'warn');")).toEqual([[view]]);
  expect(withSetup('', imports + "vi.mock('motion');")).toEqual([[view]]);
  expect(withSetup('', imports + "Object.defineProperty(Element.prototype, key, descriptor);")).toEqual([[view]]);
  expect(withSetup('', imports + "Object.defineProperty(runtime, key, descriptor);")).toEqual([[]]);
  expect(withSetup('', "const grammars = {svelte: () => import('shiki/langs/svelte.mjs')}; grammars[lang]();")).toEqual([[view]]);
});

test('commented and JS-spelled transitive setup imports cannot conceal a wrapper spy', () => {
  const patch = "import {vi} from 'vitest'; import * as runtime from '$lib/code/screen.fixture';" +
    "vi.spyOn(runtime, 'useScreen').mockReturnValue(()=>{});";
  for (const via of ["import /* setup */ './helper';", "import './helper.js';", "export * from /* setup */ './helper.js';"])
    expect(withSetup('', patch, undefined, via)).toEqual([[]]);
  expect(withSetup("vi.mock('../../screen.fixture.js');")).toEqual([[]]);
});

test('unknown namespace mutation keys remain blocked through assertions and aliases', () => {
  for (const setup of [
    'Object.defineProperty(runtime as any, key, descriptor);',
    'const alias = runtime; Object.defineProperty(alias, key, descriptor);',
    'const alias = (runtime as any)!; const next = alias; next[key] = () => {};',
    'const alias = runtime; Object.assign(alias, patch);',
  ]) expect(withSetup(setup)).toEqual([[]]);
  expect(withSetup('const alias = Element.prototype; Object.defineProperty(alias, key, descriptor);')).toEqual([[view]]);
});
