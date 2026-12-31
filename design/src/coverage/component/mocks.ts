import ts from 'typescript';
import { closure, dependencies } from '../impact.ts';
import type { lexicalBindings } from './mounts.ts';
import type { Snapshot } from '../revision.ts';

type Resolve = ReturnType<typeof lexicalBindings>;
const methods = new Set(['mock', 'doMock', 'spyOn']);

function literal(arg: ts.Expression | undefined, resolve: Resolve, seen = new Set<ts.Declaration>()): string | undefined {
  if (!arg) return;
  if (ts.isStringLiteralLike(arg)) return arg.text;
  if (ts.isParenthesizedExpression(arg) || ts.isAsExpression(arg) || ts.isTypeAssertionExpression(arg) ||
      ts.isSatisfiesExpression(arg) || ts.isNonNullExpression(arg)) return literal(arg.expression, resolve, seen);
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
  if (ts.isParenthesizedExpression(node) || ts.isAsExpression(node) || ts.isNonNullExpression(node))
    return mockApi(node.expression, resolve, seen);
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

function indirect(node: ts.Node, resolve: Resolve) {
  if (ts.isBindingElement(node) && ts.isObjectBindingPattern(node.parent)) {
    const key = node.propertyName ?? node.name;
    if (ts.isComputedPropertyName(key)) {
      const name = literal(key.expression, resolve);
      return !name || methods.has(name);
    }
    return (ts.isIdentifier(key) || ts.isStringLiteralLike(key)) && methods.has(key.text);
  }
  if (ts.isImportSpecifier(node)) return methods.has((node.propertyName ?? node.name).text);
  return (ts.isPropertyAccessExpression(node) || ts.isElementAccessExpression(node)) && escaped(node, resolve);
}

// Hoisted mocks can affect earlier cases. Ignore the mocked module and all paths
// through it, even when a factory claims to return part of the actual module.
export function mocked(file: ts.SourceFile, tree: Snapshot, graph: Map<string, string[]>, resolve: Resolve) {
  const blocked = new Set<string>();
  let uncertain = false;
  function exclude(arg?: ts.Expression) {
    if (arg && ts.isCallExpression(arg) && arg.expression.kind === ts.SyntaxKind.ImportKeyword) arg = arg.arguments[0];
    const source = literal(arg, resolve);
    if (!source || source === 'svelte' || source === 'vitest') {
      uncertain = true;
      return;
    }
    const paths = dependencies(file.fileName, 'import ' + JSON.stringify(source), tree.blobs);
    if (!paths.length && source.endsWith('.svelte')) uncertain = true;
    for (const path of paths) {
      for (const dep of closure(path, graph)) blocked.add(dep);
    }
  }
  function visit(node: ts.Node) {
    if (indirect(node, resolve)) uncertain = true;
    if (ts.isCallExpression(node)) {
      const name = method(node.expression, resolve);
      if (name === 'mock' || name === 'doMock') exclude(node.arguments[0]);
      if (name === 'spyOn') {
        const key = literal(node.arguments[1], resolve);
        if (!key || ['mount', 'useScreen', 'default'].includes(key) || node.arguments.some(ts.isSpreadElement)) uncertain = true;
      }
    }
    node.forEachChild(visit);
  }
  visit(file);
  return (path: string) => uncertain || blocked.has(path);
}
