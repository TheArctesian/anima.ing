import ts from 'typescript';
import { closure, dependencies } from '../impact.ts';
import type { Snapshot } from '../revision.ts';

function method(node: ts.Expression) {
  if (ts.isIdentifier(node)) return node.text;
  if (ts.isPropertyAccessExpression(node)) return node.name.text;
  if (ts.isElementAccessExpression(node) && ts.isStringLiteralLike(node.argumentExpression)) return node.argumentExpression.text;
}

function moduleName(arg?: ts.Expression) {
  if (arg && ts.isCallExpression(arg) && arg.expression.kind === ts.SyntaxKind.ImportKeyword) arg = arg.arguments[0];
  return arg && ts.isStringLiteralLike(arg) ? arg.text : undefined;
}

// Hoisted mocks can affect earlier cases. Ignore the mocked module and all paths
// through it, even when a factory claims to return part of the actual module.
export function mocked(file: ts.SourceFile, tree: Snapshot, graph: Map<string, string[]>) {
  const blocked = new Set<string>();
  let uncertain = false;
  function exclude(arg?: ts.Expression) {
    const source = moduleName(arg);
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
    if (ts.isCallExpression(node)) {
      const name = method(node.expression);
      if (name === 'mock' || name === 'doMock') exclude(node.arguments[0]);
      if (name === 'spyOn' && ['mount', 'useScreen'].includes(moduleName(node.arguments[1]) ?? '')) uncertain = true;
    }
    node.forEachChild(visit);
  }
  visit(file);
  return (path: string) => uncertain || blocked.has(path);
}
