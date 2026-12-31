import ts from 'typescript';
import { closure, componentImport } from '../impact.ts';
import { lexicalBindings } from './mounts.ts';
import type { Snapshot } from '../revision.ts';

type Resolve = ReturnType<typeof lexicalBindings>;
const methods = new Set(['mock', 'doMock', 'spyOn']);

function unwrapped(node: ts.Expression): ts.Expression {
  if (ts.isParenthesizedExpression(node) || ts.isAsExpression(node) || ts.isTypeAssertionExpression(node) ||
      ts.isSatisfiesExpression(node) || ts.isNonNullExpression(node)) return unwrapped(node.expression);
  return node;
}

function literal(arg: ts.Expression | undefined, resolve: Resolve, seen = new Set<ts.Declaration>()): string | undefined {
  if (!arg) return;
  arg = unwrapped(arg);
  if (ts.isStringLiteralLike(arg)) return arg.text;
  if (!ts.isIdentifier(arg)) return;
  const declaration = resolve(arg);
  if (!declaration || seen.has(declaration) || !ts.isVariableDeclaration(declaration) ||
      !ts.isVariableDeclarationList(declaration.parent) || !(declaration.parent.flags & ts.NodeFlags.Const)) return;
  seen.add(declaration);
  return literal(declaration.initializer, resolve, seen);
}

function method(node: ts.Expression, resolve: Resolve) {
  if (ts.isIdentifier(node)) return node.text;
  if (ts.isPropertyAccessExpression(node)) return node.name.text;
  if (ts.isElementAccessExpression(node)) return literal(node.argumentExpression, resolve);
}

function mockApi(node: ts.Expression, resolve: Resolve, seen = new Set<ts.Expression>()): boolean {
  if (seen.has(node)) return true;
  seen.add(node);
  node = unwrapped(node);
  if (ts.isPropertyAccessExpression(node)) return ['vi', 'vitest'].includes(node.name.text);
  if (!ts.isIdentifier(node)) return false;
  if (['vi', 'vitest'].includes(node.text)) return true;
  const binding = resolve(node);
  if (binding && ts.isImportSpecifier(binding)) return ['vi', 'vitest'].includes((binding.propertyName ?? binding.name).text);
  return !!binding && ts.isVariableDeclaration(binding) && !!binding.initializer && mockApi(binding.initializer, resolve, seen);
}

// Once the method escapes a direct call we cannot prove which module or key it intercepts.
function escaped(node: ts.PropertyAccessExpression | ts.ElementAccessExpression, resolve: Resolve) {
  const name = method(node, resolve);
  const parent = node.parent;
  if (ts.isCallExpression(parent) && parent.expression === node) return !name;
  if (!name) return mockApi(node.expression, resolve);
  if (name === 'mock' && ts.isPropertyAccessExpression(parent) &&
      ['calls', 'results', 'lastCall', 'instances', 'contexts', 'invocationCallOrder', 'settledResults'].includes(parent.name.text)) return false;
  return methods.has(name);
}

function mockKey(key: ts.Node, resolve: Resolve) {
  if (ts.isComputedPropertyName(key)) {
    const name = literal(key.expression, resolve);
    return !name || methods.has(name);
  }
  return (ts.isIdentifier(key) || ts.isStringLiteralLike(key)) && methods.has(key.text);
}

// Assignment patterns are ObjectLiteralExpression nodes, unlike declarations.
function pattern(node: ts.Node, resolve: Resolve): boolean {
  if (ts.isParenthesizedExpression(node) || ts.isArrayLiteralExpression(node) || ts.isObjectLiteralExpression(node))
    return node.forEachChild(child => pattern(child, resolve) || undefined) === true;
  if (ts.isPropertyAssignment(node)) return mockKey(node.name, resolve) || pattern(node.initializer, resolve);
  if (ts.isShorthandPropertyAssignment(node)) return mockKey(node.name, resolve);
  if (ts.isBinaryExpression(node)) return pattern(node.left, resolve);
  return false;
}

function indirect(node: ts.Node, resolve: Resolve) {
  if (ts.isBindingElement(node) && ts.isObjectBindingPattern(node.parent))
    return mockKey(node.propertyName ?? node.name, resolve);
  if (ts.isImportSpecifier(node)) return methods.has((node.propertyName ?? node.name).text);
  if (ts.isForOfStatement(node) || ts.isForInStatement(node)) return pattern(node.initializer, resolve);
  return (ts.isPropertyAccessExpression(node) || ts.isElementAccessExpression(node)) && escaped(node, resolve);
}

function protectedKey(name?: string) {
  return !name || ['mount', 'useScreen', 'default'].includes(name);
}

function writesProtected(target: ts.Expression | undefined, name: string | undefined, resolve: Resolve) {
  return name === undefined ? namespace(target, resolve) : protectedKey(name);
}

function mutation(node: ts.Node, resolve: Resolve) {
  if (ts.isBinaryExpression(node) && node.operatorToken.kind >= ts.SyntaxKind.FirstAssignment &&
      node.operatorToken.kind <= ts.SyntaxKind.LastAssignment) {
    const left = unwrapped(node.left);
    if (ts.isPropertyAccessExpression(left) || ts.isElementAccessExpression(left))
      return writesProtected(left.expression, method(left, resolve), resolve);
    return pattern(left, resolve);
  }
  if (!ts.isCallExpression(node)) return false;
  const name = method(node.expression, resolve);
  if (name === 'defineProperty' || name === 'set' && node.expression.getText() === 'Reflect.set')
    return writesProtected(node.arguments[0], literal(node.arguments[1], resolve), resolve);
  return (name === 'assign' || name === 'defineProperties') && namespace(node.arguments[0], resolve);
}

function namespace(node: ts.Expression | undefined, resolve: Resolve, seen = new Set<ts.Declaration>()): boolean {
  if (!node) return false;
  const target = unwrapped(node);
  if (!ts.isIdentifier(target)) return false;
  const binding = resolve(target, 'mutation');
  if (!binding) return false;
  if (ts.isNamespaceImport(binding) || seen.has(binding)) return true;
  if (!ts.isVariableDeclaration(binding)) return false;
  seen.add(binding);
  return namespace(binding.initializer, resolve, seen);
}

// Hoisted mocks can affect earlier cases. Ignore the mocked module and all paths
// through it, even when a factory claims to return part of the actual module.
function mocked(file: ts.SourceFile, tree: Snapshot, graph: Map<string, string[]>, resolve: Resolve) {
  const blocked = new Set<string>();
  let uncertain = false;
  function exclude(arg?: ts.Expression) {
    if (arg && ts.isCallExpression(arg) && arg.expression.kind === ts.SyntaxKind.ImportKeyword) arg = arg.arguments[0];
    const source = literal(arg, resolve);
    if (!source || source === 'svelte' || source === 'vitest') {
      uncertain = true;
      return;
    }
    const path = componentImport(file.fileName, source, tree.blobs);
    if (!path && source.endsWith('.svelte')) uncertain = true;
    if (path) for (const dep of closure(path, graph)) blocked.add(dep);
  }
  function visit(node: ts.Node) {
    if (indirect(node, resolve) || mutation(node, resolve)) uncertain = true;
    if (ts.isCallExpression(node)) {
      const name = method(node.expression, resolve);
      if (name === 'mock' || name === 'doMock') exclude(node.arguments[0]);
      if (name === 'spyOn') {
        const key = literal(node.arguments[1], resolve);
        if (protectedKey(key) || node.arguments.some(ts.isSpreadElement)) uncertain = true;
      }
    }
    node.forEachChild(visit);
  }
  visit(file);
  return (path: string) => uncertain || blocked.has(path);
}

// Imported setup files can install a spy before the test factory is evaluated.
// Parse each reachable helper at most once per snapshot, without executing imports.
export function mockChecks(tree: Snapshot, graph: Map<string, string[]>) {
  const cache = new Map<string, ReturnType<typeof mocked> | null>();
  function helper(path: string) {
    if (cache.has(path)) return cache.get(path);
    cache.set(path, null);
    if (!/\.[cm]?[jt]sx?$/.test(path) || !tree.blobs.has(path)) return;
    const text = tree.read(path);
    if (!/\b(vitest|vi|mock|doMock|spyOn|useScreen|mount|definePropert(?:y|ies))\b|screen\.fixture|import\s*\*/.test(text)) return;
    const file = ts.createSourceFile(path, text, ts.ScriptTarget.Latest, true);
    const check = mocked(file, tree, graph, lexicalBindings(file));
    cache.set(path, check);
    return check;
  }
  return (file: ts.SourceFile, resolve: Resolve) => {
    const checks = [mocked(file, tree, graph, resolve)];
    for (const path of closure(file.fileName, graph)) {
      if (path === file.fileName) continue;
      const check = helper(path);
      if (check) checks.push(check);
    }
    return (path: string) => checks.some(check => check(path));
  };
}
