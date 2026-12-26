import { expect, test } from 'bun:test';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { namedScenarios, scenarios } from '../../../src/coverage/scenarios.ts';
import { collect } from '../../../src/coverage/snapshot.ts';

const display = 'apps/desktop/remote-display/ios/Display/';
const path = display + 'Tests/CanvasSessionTests.swift';
const surface = display + 'Sources/RemoteDisplay/RemoteScreen.swift';
const source = [
  'import Testing',
  '/* @Test func commentedOut() {} */',
  '@Suite("A session") struct CanvasSessionTests {',
  '  @Test func closes() async throws {}',
  '}',
  '#if os(iOS)',
  '@MainActor struct NativeScreenTests {',
  '  // @Test func skipped() {}',
  '  let text = """',
  '  @Test func justText() {}',
  '  """',
  '  @Test',
  '  func closes() throws { let page = UIView() }',
  '  @Test(arguments: [1, 2]) func checks(_ size: Int) {}',
  '}',
  '#endif',
].join('\n');

test('DS-14: Swift Testing identities include the suite and survive source line moves', () => {
  const root = mkdtempSync(join(tmpdir(), 'swift-scenarios-'));
  try {
    const files = new Map([
      [path, source], [surface, 'final class RemoteScreen { let page = UIView() }'],
      [display + 'Tests/FakeHub.swift', 'class Helper { let page = UIView() }'],
      [display + 'Sources/ExampleTests.swift', source], ['unrelated/Tests/Other.swift', source],
    ]);
    for (const [name, text] of files) {
      mkdirSync(join(root, name, '..'), { recursive: true });
      writeFileSync(join(root, name), text);
    }
    const rows = scenarios(root);
    expect(rows.map(row => [row.kind, row.title, row.line, row.dynamic])).toEqual([
      ['swift', 'CanvasSessionTests/closes()', 4, false],
      ['swift', 'NativeScreenTests/closes()', 12, false],
      ['swift', 'NativeScreenTests/checks()', 14, true],
    ]);
    const shifted = namedScenarios([path], name => '\n' + readFileSync(join(root, name), 'utf8'));
    expect(shifted.map(row => row.id)).toEqual(rows.map(row => row.id));
    const tree = { sha: 'a'.repeat(40), blobs: new Map([...files.keys()].map(name => [name, 'b'.repeat(40)])),
      read: (name: string) => files.get(name) ?? '' };
    const snapshot = collect(tree, root, { records: [], artifacts: () => undefined, targets: [] });
    expect(snapshot.scenarios.map(row => row.id)).toEqual(rows.map(row => row.id));
    expect(snapshot.surfaces.map(row => row.path)).toEqual([surface]);
    expect(snapshot.surfaces[0]).toMatchObject({ scenarios: false, regression: false, design: false });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('DS-14: a static Swift binding describes a case without granting design or regression credit', () => {
  const root = mkdtempSync(join(tmpdir(), 'swift-binding-'));
  try {
    const tree = {
      sha: 'a'.repeat(40), blobs: new Map([[path, 'b'.repeat(40)], [surface, 'c'.repeat(40)]]),
      read: (name: string) => name === path ? source : 'final class RemoteScreen { let page = UIView() }',
    };
    const evidence = { artifacts: () => undefined, targets: [] };
    const listing = collect(tree, root, { ...evidence, records: [] });
    const check = (index: number) => {
      const { id, fingerprint } = listing.scenarios[index];
      const review = {
        path: surface, commit: tree.sha, fingerprint: listing.surfaces[0].fingerprint,
        trigger: 'Hide screen', owner: 'DS-14', platform: 'iOS', capability: 'Remote display',
        states: ['hidden'], configurations: ['simulator'], exclusions: [],
        bindings: [{ scenario: id, blob: fingerprint, steps: 'Switch tabs' }],
        cases: [{ scenario: id, state: 'hidden', configuration: 'simulator', expected: 'Tap cancelled' }],
      };
      return collect(tree, root, { ...evidence, records: [review] }).surfaces[0];
    };
    expect(listing.scenarios[1].id).toBe('swift:' + path + ':NativeScreenTests%2Fcloses()');
    expect(check(1)).toMatchObject({ discovery: true, scenarios: true, design: false, regression: false });
    expect(check(2)).toMatchObject({ scenarios: false, design: false, regression: false });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('DS-14: account-session tests are discoverable without counting their simulated sheet as a surface', () => {
  const folder = 'apps/desktop/account-session/ios/';
  const testPath = folder + 'Tests/AccountSessionTests.swift';
  const plugin = folder + 'Sources/AccountSessionPlugin.swift';
  const sample = [
    'private final class TestSession: ASWebAuthenticationSession {}',
    '@Suite("Phone account sheet", .serialized)',
    '@MainActor struct AccountSessionTests {',
    '  @Test func failedStartCanBeRetried() async throws {}',
    '}',
  ].join('\n');
  const files = new Map([
    [testPath, sample], [plugin, 'class AccountSessionPlugin { var session: ASWebAuthenticationSession? }'],
    [folder + 'Tests/Helpers.swift', 'class TestPage: UIView {}'],
    [folder + 'Sources/OtherTests.swift', sample],
  ]);
  const root = mkdtempSync(join(tmpdir(), 'swift-account-'));
  try {
    for (const [name, text] of files) {
      mkdirSync(join(root, name, '..'), { recursive: true });
      writeFileSync(join(root, name), text);
    }
    const tree = { sha: 'a'.repeat(40), blobs: new Map([...files.keys()].map(name => [name, 'b'.repeat(40)])),
      read: (name: string) => files.get(name) ?? '' };
    const listing = collect(tree, root, { records: [], artifacts: () => undefined, targets: [] });
    const id = 'swift:' + testPath + ':AccountSessionTests%2FfailedStartCanBeRetried()';
    expect(scenarios(root).map(row => row.id)).toEqual([id]);
    expect(listing.scenarios.map(row => row.id)).toEqual([id]);
    expect(listing.surfaces.map(row => row.path)).toEqual([plugin]);
    expect(listing.surfaces[0]).toMatchObject({ scenarios: false, design: false, regression: false });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('DS-14: only test files contribute native clipboard conversion scenarios', () => {
  const engine = 'apps/desktop/remote-display/ios/Engine/';
  const file = engine + 'Tests/ClipboardConversionTests.swift';
  const sample = 'struct ClipboardConversionTests { @Test func textMayPrecedeTheFirstTag() {} }';
  const rows = namedScenarios([file, engine + 'Sources/ExampleTests.swift'], () => sample);
  expect(rows.map(row => row.id)).toEqual(['swift:' + file + ':ClipboardConversionTests%2FtextMayPrecedeTheFirstTag()']);
});

test('DS-14: workspace preview recovery layouts are discoverable by suite and state', () => {
  const file = 'apps/desktop/workspace-preview/ios/Tests/PreviewFailureTests.swift';
  const sample = '@MainActor struct PreviewFailureTests { @Test func compact() {} @Test func expanded() {} }';
  const rows = namedScenarios([file], () => sample);
  expect(rows.map(row => row.title).sort()).toEqual(['PreviewFailureTests/compact()', 'PreviewFailureTests/expanded()']);
});
