import { expect, test } from 'bun:test';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { discover } from '../../src/coverage/discover.ts';

test('keeps nested and gated candidates distinct from specimens and fixtures', () => {
  const cases = [
    ['apps/client/src/routes/(gated)/[id]/+page.svelte', 'page'],
    ['apps/client/src/routes/+layout.svelte', 'layout'],
    ['apps/client/src/routes/+error.svelte', 'error'],
    ['apps/client/src/routes/legacy/+page.ts', 'route'],
    ['apps/client/src/lib/desktop/Menu.svelte', 'component'],
    ['apps/client/src/lib/devices/form/remote/test/RemoteTest.svelte', 'component'],
    ['apps/client/src/lib/forms/tests/Host.svelte', 'fixture'],
    ['apps/client/src/routes/specimen/+page.svelte', 'specimen'],
    ['apps/client/src/routes/code-kit/palette/+page.ts', 'specimen'],
  ];
  const paths = cases.map(([path]) => path);
  expect(discover('.', [...paths, ...paths].reverse(), () => '')).toEqual(
    cases.map(([path, kind]) => ({ path, kind })).sort((a, b) => a.path < b.path ? -1 : 1),
  );
});

test('finds markup and imperative candidates outside SvelteKit from the supplied snapshot alone', () => {
  const snapshot: Record<string, string> = {
    'apps/desktop/Screen.swift': 'class Screen: UIViewController {}',
    'apps/desktop/Panel.kt': '@Composable fun Panel() {}',
    'apps/desktop/src-tauri/src/tray.rs': 'use tauri::tray::TrayIconBuilder;',
    'apps/desktop/tauri.ios.conf.json': '{}',
    'apps/desktop/res/layout-land/main.xml': '<FrameLayout />',
    'apps/client/src/draw.ts': 'canvas.getContext("2d")',
    'crates/hub/callback.rs': 'let s = "<!doctype html>";',
    'os/console/index.html': '',
    'os/console/navigation.js': '',
    'os/installer/show.qml': '',
  };
  const scan = discover('/missing', Object.keys(snapshot), (path) => snapshot[path]);
  expect(Object.fromEntries(scan.map(({ path, kind }) => [path, kind]))).toEqual({
    'apps/desktop/Screen.swift': 'native',
    'apps/desktop/Panel.kt': 'native',
    'apps/desktop/src-tauri/src/tray.rs': 'native',
    'apps/desktop/tauri.ios.conf.json': 'native-config',
    'apps/desktop/res/layout-land/main.xml': 'native',
    'apps/client/src/draw.ts': 'scripted',
    'crates/hub/callback.rs': 'embedded-html',
    'os/console/index.html': 'html',
    'os/console/navigation.js': 'scripted',
    'os/installer/show.qml': 'template',
  });
});

test('keeps OS permission prompts and browser consent in the review queue', () => {
  const prompts = new Map([
    ['apps/desktop/Location.swift', 'manager.requestWhenInUseAuthorization()'],
    ['apps/desktop/Location.kt', 'requestPermissionForAlias("position", invoke, "start")'],
    ['crates/app/dialog.rs', 'const PROMPT: &str = "/usr/bin/pkexec";'],
    ['crates/remote/elevation.rs', 'do shell script with administrator privileges'],
    ['apps/client/src/location.ts', 'navigator.geolocation.getCurrentPosition(show)'],
  ]);
  const paths = [...prompts.keys()];
  expect(discover('.', paths, (path) => prompts.get(path) ?? '').map(({ path }) => path)).toEqual(paths.sort());
});

test('skips mockups, environment files, dependencies and test scripts before reading', () => {
  const paths = ['docs/mockup/index.html', '.env.ts', '.env/local.ts', 'apps/client/browser/gallery/view.ts',
    'node_modules/x/lib.rs', '../outside.rs', 'apps/client/src/status.test.ts'];
  expect(discover('.', paths, () => { throw new Error('Unexpected read'); })).toEqual([]);
});

test('scans tracked and new files, leaving out ignored files, symlinks and local deletions', () => {
  const root = mkdtempSync(join(tmpdir(), 'anima-discover-'));
  const git = (...args: string[]) => execFileSync('git', args, { cwd: root });
  try {
    git('init', '-q');
    const put = (name: string, body = '') => writeFileSync(join(root, name), body);
    put('.gitignore', 'Compiled.svelte\n');
    put('Kept.svelte');
    put('Gone.svelte');
    git('add', '.');
    rmSync(join(root, 'Gone.svelte'));
    put('Compiled.svelte');
    put('New view.svelte');
    symlinkSync('Kept.svelte', join(root, 'Alias.svelte'));
    expect(discover(root).map(({ path }) => path)).toEqual(['Kept.svelte', 'New view.svelte']);
  } finally {
    rmSync(root, { recursive: true });
  }
});
