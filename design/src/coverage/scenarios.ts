import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import ts from 'typescript';
import { componentDeclarations, componentTests } from './component/vitest.ts';
import { swiftDeclarations, swiftTests } from './native/swift.ts';
import { screenNames } from './screen-names.ts';

const browser = 'apps/client/browser/';
const files = new Bun.Glob(browser + '**/*.{spec,gallery}.ts');
const design = new Bun.Glob(browser + 'design/**/{capture,*.scene}.ts');
const screens = new Bun.Glob(browser + 'gallery/**/screens{,-*}.ts');
const sources = [files, screens, design, ...swiftTests, componentTests];

/**
 * DS-00 source inventory, never execution or design evidence. A screen is a named gallery or board
 * input (including gated and inactive fixtures). Browser tests can also be nonvisual. A gallery
 * test can take many pictures, delegate to helpers, or take none at all. Do not sum these
 * categories to infer the number of pictures, reachable states or approved surfaces.
 */
export interface Scenario {
  id: string;
  path: string;
  line: number;
  kind: 'screen' | 'gallery' | 'browser' | 'swift' | 'component' | 'unresolved';
  title: string;
  /** A template, loop or parameterized test that needs a runtime listing to enumerate its cases. */
  dynamic: boolean;
  /** Names of switches referenced in the module. Never read their values. */
  switches: string[];
  /** Lines of screenshot calls in this declaration only. Helpers can contain more. */
  captures: number[];
}

type Declaration = Pick<Scenario, 'title' | 'line' | 'dynamic' | 'captures'>;

function walk(node: ts.Node, visit: (node: ts.Node) => void): void {
  visit(node);
  node.forEachChild((child) => walk(child, visit));
}

function switches(file: ts.SourceFile): string[] {
  const names = new Set<string>();
  walk(file, (node) => {
    if (ts.isElementAccessExpression(node) && node.expression.getText() === 'process.env' && ts.isStringLiteralLike(node.argumentExpression)) {
      names.add(node.argumentExpression.text);
    }
    if (ts.isPropertyAccessExpression(node) && node.expression.getText() === 'process.env') names.add(node.name.text);
  });
  return [...names].sort();
}

function line(node: ts.Node): number {
  return node.getSourceFile().getLineAndCharacterOfPosition(node.getStart()).line + 1;
}

function captures(node: ts.Node): number[] {
  const lines: number[] = [];
  walk(node, (child) => {
    if (!ts.isCallExpression(child)) return;
    const called = child.expression;
    if (ts.isPropertyAccessExpression(called) && called.name.text === 'screenshot') lines.push(line(child));
  });
  return lines;
}

function repeated(call: ts.Node): boolean {
  for (let parent = call.parent; parent; parent = parent.parent) {
    if (ts.isIterationStatement(parent, false) || ts.isFunctionDeclaration(parent)) return true;
    if (ts.isCallExpression(parent) && ts.isPropertyAccessExpression(parent.expression)) {
      const { name, expression } = parent.expression;
      if (name.text === 'forEach' || name.text === 'map') return true;
      if (name.text === 'describe' && expression.getText() === 'test' && !ts.isStringLiteralLike(parent.arguments[0])) return true;
    }
  }
  return false;
}

function tests(file: ts.SourceFile): Declaration[] {
  const found: Declaration[] = [];
  walk(file, (node) => {
    if (!ts.isCallExpression(node) || !/^test(?:\.(?:only|skip|fixme|fail))?$/.test(node.expression.getText())) return;
    const [name] = node.arguments;
    if (!name || node.arguments.length < 2) return;
    // A conditional test.skip(condition, reason) is a gate on a suite, not another test.
    if (node.expression.getText() !== 'test' && ts.isStringLiteralLike(node.arguments[1])) return;
    const literal = ts.isStringLiteralLike(name);
    found.push({ title: literal ? name.text : name.getText(), line: line(node), dynamic: !literal || repeated(node), captures: captures(node) });
  });
  return found;
}

function catalogue(path: string, source: string): Scenario[] {
  if (swiftTests.some(pattern => pattern.match(path))) return identify(path, [], swiftDeclarations(source));
  const file = ts.createSourceFile(path, source, ts.ScriptTarget.Latest, true);
  const kind: Scenario['kind'] = path.endsWith('.gallery.ts') ? 'gallery' : path.endsWith('.spec.ts') ? 'browser' : 'screen';
  const keys = switches(file);
  if (componentTests.match(path)) return identify(path, keys, componentDeclarations(file));
  const declarations = kind === 'screen' ? [] : tests(file).map((row) => ({ ...row, kind }));
  const inputs = kind === 'browser' ? [] : screenNames(file).map((row) => ({ ...row, kind: 'screen' as const }));
  const rows = [...inputs, ...declarations];
  if (rows.length === 0) {
    return [{ id: 'unresolved:' + path, path, kind: 'unresolved', switches: keys, dynamic: true, title: path, line: 1, captures: captures(file) }];
  }
  return identify(path, keys, rows);
}

function identify(path: string, keys: string[], rows: Omit<Scenario, 'id' | 'path' | 'switches'>[]): Scenario[] {
  const counts = new Map<string, number>();
  return rows.map((row) => {
    const key = row.kind + ':' + path + ':' + encodeURIComponent(row.title);
    const count = (counts.get(key) ?? 0) + 1;
    counts.set(key, count);
    return { id: count === 1 ? key : key + ':' + count, path, switches: keys, ...row };
  });
}

/** Static discovery only. Never import a test or start the synthetic hub while scanning an incoming tree. */
export function scenarios(root: string): Scenario[] {
  const options = { cwd: root, onlyFiles: true, followSymlinks: false };
  const paths = new Set(sources.flatMap(pattern => [...pattern.scanSync(options)]));
  return namedScenarios([...paths], path => readFileSync(join(root, path), 'utf8'));
}

export function namedScenarios(paths: string[], read: (path: string) => string): Scenario[] {
  return paths.filter(path => sources.some(pattern => pattern.match(path)))
    .sort().flatMap(path => catalogue(path, read(path)));
}
