import { expect, test } from 'bun:test';
import { swiftDeclarations } from '../../../src/coverage/native/swift.ts';

test('DS-14: closure arguments leave the parameterized declaration pending enumeration', () => {
  const rows = swiftDeclarations([
    'struct Panel {',
    '  @Test(arguments: [1, 2].map { value in',
    '    func helper() -> Int { value }',
    '    return helper()',
    '  })',
    '  @MainActor func sizes(_ value: Int) {}',
    '  @Test func next() {}',
    '}',
  ].join('\n'));
  expect(rows.map(({ title, line, dynamic }) => [title, line, dynamic])).toEqual([
    ['Panel/sizes()', 2, true], ['Panel/next()', 7, false],
  ]);
});

test('DS-14: nested Swift comments cannot invent tests or change line numbers', () => {
  const source = [
    'let marker = "/*"',
    '/* hidden /* nested /* deep */ */',
    '  @Test func imaginary() {}',
    '  // */ @Test func visible() {}',
    '// /* @Test func ignored() {}',
    '@Test func alsoVisible() {}',
  ].join('\n');
  expect(swiftDeclarations(source).map(({ title, line }) => [title, line])).toEqual([
    ['visible()', 4], ['alsoVisible()', 6],
  ]);
});

test('DS-14: a qualified extension has the same path as its nested suite', () => {
  const nested = 'struct Outer { struct Inner { enum Deep { @Test func draw() {} } } }';
  const extended = 'extension Outer.Inner.Deep { @Test func draw() {} }';
  expect(swiftDeclarations(extended)).toEqual(swiftDeclarations(nested));
  expect(swiftDeclarations(extended)[0]?.title).toBe('Outer/Inner/Deep/draw()');
});
