import { afterEach, expect, test } from 'bun:test';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { scenarios } from '../../src/coverage/scenarios.ts';

const roots: string[] = [];
afterEach(() => {
  for (const path of roots.splice(0)) rmSync(path, { recursive: true, force: true });
});

function tree(files: Record<string, string>) {
  const root = mkdtempSync(join(tmpdir(), 'scenarios-'));
  roots.push(root);
  for (const [name, content] of Object.entries(files)) {
    const path = join(root, 'apps/client/browser', name);
    mkdirSync(join(path, '..'), { recursive: true });
    writeFileSync(path, content);
  }
  return root;
}

test('DS-00 collects declarations without running test modules or assuming a picture passed review', () => {
  const root = tree({
    'gallery/group/menu.gallery.ts': [
      "throw Error('must not run')",
      "// test('ignored', () => {})",
      "test.skip(process.env['GALLERY_MENU'] !== '1', 'opt in');",
      "for (const theme of themes) test('menu', async () => { await page.screenshot(); });",
      "test('menu', body);",
    ].join('\n'),
    'access.spec.ts': "test.describe('access', () => { test('hidden', body); });",
    'ignore.ts': "test('not a runner', body);",
    'gallery/unrecognised.gallery.ts': 'registerCases();',
  });
  const results = scenarios(root);
  expect(scenarios(root)).toEqual(results);
  expect(results.map((row) => row.kind)).toEqual(['browser', 'gallery', 'gallery', 'unresolved']);
  expect(results[1]).toMatchObject({
    path: 'apps/client/browser/gallery/group/menu.gallery.ts', dynamic: true,
    switches: ['GALLERY_MENU'], captures: [4], line: 4,
  });
  expect(new Set(results.map((row) => row.id)).size).toBe(4);
  expect(results[3].dynamic).toBe(true);
});

test('DS-00 lists named screens without counting selectors as screens or executing unknown expressions', () => {
  const root = tree({
    'gallery/screens-settings.ts': [
      "const sections = ['API keys', 'VPN'] as const;",
      "function make(name) {return {name:`settings-${name.toLowerCase().replaceAll(' ', '-')}`, open: () => select({name:'ignored'})}}",
      "const screens = [...sections.map(make), make('Account'), {name: getName(), open: display}]",
    ].join('\n'),
    'gallery/kit/kit.gallery.ts': "const SHOTS = [{name:'composer', part:'kit'}]; test(shot.name, body);",
    'design/board/board.scene.ts': "const SCENES = [{name:'agent', open: launch}];",
    'design/capture.ts': "const VIEWS = [...routes({a:'/a'}), ...['waits','fails'].flatMap(hub => Object.entries({logs:'/logs'}).map(([name,path])=>({name:`state-${hub}-${name}`,path})))];",
  });
  const cases = scenarios(root);
  expect(cases.filter((item) => item.kind === 'screen').map((item) => item.title)).toEqual([
    'agent', 'a', 'state-waits-logs', 'state-fails-logs', 'composer', 'settings-api-keys', 'settings-vpn', 'settings-account', 'getName()',
  ]);
  expect(cases.filter((item) => item.dynamic).map((item) => item.title)).toEqual(['shot.name', 'getName()']);
});
