import { expect, test } from 'bun:test';
import { changes, closure, dependencies, impact } from '../../src/coverage/impact.ts';

test('resolves local Svelte, lazy, style and library imports without traversing packages', () => {
  const names = ['apps/client/src/lib/test.svelte.ts', 'a/component.svelte', 'a/shared.css'];
  const files = new Map(names.map(path => [path, 'blob']));
  const source = "import { a } from '$lib/test.svelte'; import('./component.svelte'); @import './shared.css'; import 'svelte';";
  expect(dependencies('a/main.ts', source, files)).toEqual(names.sort());
});

test('cycles terminate and dependency edits invalidate unchanged callers', () => {
  expect([...closure('a', new Map([['a', ['b']], ['b', ['c', 'a']]]))]).toEqual(['a', 'b', 'c']);
  const a = { path: 'a', blob: '1', fingerprint: '1' };
  const b = { ...a, path: 'b' };
  expect(changes([a, b, { ...a, path: 'd' }], [{ ...a, fingerprint: '2' }, { ...b, blob: '2' }, { ...a, path: 'c' }]))
    .toEqual({ added: ['c'], edited: ['b'], impacted: ['a'], removed: ['d'] });
});

function fixture(files: Record<string, string>) {
  const blobs = new Map(Object.entries(files));
  const tree = { sha: 'fixture', blobs, read: (path: string) => files[path] };
  const before = impact(tree);
  const affected = (target: string, edit: string) => {
    if (!blobs.has(edit)) throw new Error('Missing fixture ' + edit);
    const after = impact({ ...tree, blobs: new Map(blobs).set(edit, 'changed') });
    return after.fingerprint(target) !== before.fingerprint(target);
  };
  return { before, affected };
}

test('nested route layouts, shared shell imports and sibling loads affect the right pages', () => {
  const routes = 'apps/client/src/routes/';
  const page = routes + 'hosting/[id]/+page.svelte';
  const sibling = routes + 'settings/+page.svelte';
  const layout = routes + 'hosting/+layout.svelte';
  const load = routes + 'hosting/[id]/+page.server.ts';
  const nav = 'apps/client/src/lib/Nav.svelte';
  const { before, affected } = fixture({
    [routes + '+layout.svelte']: "import Nav from '$lib/Nav.svelte';",
    [nav]: '', [layout]: '', [load]: '', [page]: '', [sibling]: '',
  });
  expect(before.graph[page]).toEqual([routes + '+layout.svelte', layout, load]);
  expect(affected(page, layout)).toBe(true);
  expect(affected(page, load)).toBe(true);
  expect(affected(sibling, layout)).toBe(false);
  expect(affected(sibling, load)).toBe(false);
  expect(affected('apps/client/src/lib/Field.svelte', nav)).toBe(true);
});

test('browser scenarios include imported steps, implicit setup and synthetic fixtures', () => {
  const browser = 'apps/client/browser/';
  const screen = browser + 'gallery/screens-settings.ts';
  const steps = browser + 'gallery/steps.ts';
  const helper = browser + 'acceptance/screens.ts';
  const setup = browser + 'playwright.config.ts';
  const synthetic = browser + 'synthetic/fixtures.ts';
  const page = 'apps/client/src/routes/+page.svelte';
  const { affected } = fixture({
    [screen]: "import { openSettings } from './steps';",
    [steps]: "export { openDevices } from '../acceptance/screens';",
    [helper]: '', [setup]: '', [synthetic]: '', [page]: '',
  });
  for (const path of [steps, helper, setup, synthetic]) {
    expect(affected(screen, path)).toBe(true);
    expect(affected(page, path)).toBe(false);
  }
});

test('native fallback covers platform descriptors and resources without unrelated documentation', () => {
  const view = 'apps/desktop/ios/View.swift';
  const config = 'apps/desktop/src-tauri/tauri.ios.conf.json';
  const slide = 'os/installer/calamares/show.qml';
  const docs = 'docs/sample.html';
  const { affected } = fixture({ [view]: '', [config]: '', [slide]: '', [docs]: '', 'Cargo.lock': '' });
  expect(affected(view, config)).toBe(true);
  expect(affected(view, 'Cargo.lock')).toBe(true);
  expect(affected(view, docs)).toBe(false);
  expect(affected(slide, config)).toBe(false);
});

test('standalone Vite windows depend on their host document, startup code, styles and build configuration', () => {
  const window = 'apps/client/src/voice-bar/';
  const bar = window + 'Bar.svelte';
  const nested = window + 'parts/Meter.svelte';
  const unrelated = 'apps/client/src/lib/voice/VoiceButton.svelte';
  const config = 'apps/client/vite.voice-bar.config.ts';
  const { affected } = fixture({
    [window + 'index.html']: '<script type="module" src="./main.ts"></script>',
    [window + 'main.ts']: "import './bar.css'; import Bar from './Bar.svelte';",
    [window + 'bar.css']: "@import './fonts.css';",
    [window + 'fonts.css']: '',
    [bar]: "import Meter from './parts/Meter.svelte';",
    [nested]: '', [unrelated]: '', [config]: '',
  });
  for (const edit of [window + 'index.html', window + 'main.ts', window + 'bar.css', window + 'fonts.css', config]) {
    expect(affected(bar, edit)).toBe(true);
    expect(affected(nested, edit)).toBe(true);
    expect(affected(unrelated, edit)).toBe(false);
  }
});

test('component signatures follow fixtures and view imports without changing production dependencies', () => {
  const lib = 'apps/client/src/lib/widget/';
  const root = lib + 'panel.svelte.test.ts';
  const view = lib + 'Panel.svelte';
  const source = {
    [view]: "import './render'",
    [lib + 'render.ts']: 'render',
    [lib + 'other.ts']: 'other',
    'apps/client/vite.config.ts': 'config',
  };
  const baseline = fixture(source).before;
  const { before, affected } = fixture({
    ...source,
    [root]: "import Panel from '$lib/widget/Panel.svelte'; import { data } from './fixture'",
    [lib + 'fixture.ts']: "export { data } from './input'",
    [lib + 'input.ts']: "import './fixture'",
  });
  expect(before.fingerprint(view)).toBe(baseline.fingerprint(view));
  expect(before.graph[root]).toContain(view);
  for (const change of [root, view, lib + 'render.ts', lib + 'fixture.ts', lib + 'input.ts', 'apps/client/vite.config.ts']) {
    expect(affected(root, change)).toBe(true);
  }
  expect(affected(root, lib + 'other.ts')).toBe(false);
  expect(affected(view, lib + 'input.ts')).toBe(false);
});

test('isolated client tests include local config, replacement components and nested fixture imports', () => {
  const dir = 'apps/client/tests/mac-profiles/';
  const root = dir + 'profiles.test.ts';
  const { affected } = fixture({
    [root]: "import Fixture from './Fixture.svelte'",
    [dir + 'Fixture.svelte']: "import './synthetic'",
    [dir + 'synthetic.ts']: 'mock',
    [dir + 'vite.config.ts']: "const alias = { replacement: path('Omitted.svelte') }",
    [dir + 'Omitted.svelte']: 'replacement',
    [dir + 'unrelated.ts']: 'other',
  });
  for (const change of ['Fixture.svelte', 'synthetic.ts', 'vite.config.ts', 'Omitted.svelte']) {
    expect(affected(root, dir + change)).toBe(true);
  }
  expect(affected(root, dir + 'unrelated.ts')).toBe(false);
});

test('commented setup imports and JS-to-TS redirects affect component signatures transitively', () => {
  const dir = 'apps/client/src/lib/widget/';
  const root = dir + 'test.svelte.test.ts';
  const setup = dir + 'setup.ts';
  const helper = dir + 'helper.ts';
  const files = { [setup]: "export * from /* helper */ './helper.js';", [helper]: 'export const changed = true;' };
  const { before, affected } = fixture({ ...files, [root]: "import /* setup */ './setup';" });
  expect(before.graph[root]).toContain(setup);
  expect(before.graph[setup]).toContain(helper);
  expect(affected(root, setup)).toBe(true);
  expect(affected(root, helper)).toBe(true);
  expect(before.fingerprint(setup)).toBe(fixture(files).before.fingerprint(setup));
});
