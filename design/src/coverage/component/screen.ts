import { createHash } from 'node:crypto';
import ts from 'typescript';
import { dependencies } from '../impact.ts';
import type { Snapshot } from '../revision.ts';
import { imported, type lexicalBindings } from './mounts.ts';

const path = 'apps/client/src/lib/code/screen.fixture.ts';
// This implementation returns (screen, props) => … mount(screen, { target, props }).
// Re-review changes to the wrapper before relying on that argument contract again.
const reviewed = '5b3fe7497912da7f0463a6172292a4f8e25a24c5a5ec2050bdfe9341b6d617e5';

function factory(node: ts.VariableDeclaration, resolve: ReturnType<typeof lexicalBindings>) {
  const call = node.initializer;
  if (!ts.isIdentifier(node.name) || !call || !ts.isCallExpression(call) ||
      !ts.isIdentifier(call.expression) || call.arguments.length || ts.isOptionalChain(call)) return;
  const symbol = resolve(call.expression);
  if (!symbol || !ts.isImportSpecifier(symbol)) return;
  const module = symbol.parent.parent.parent.moduleSpecifier;
  if (!ts.isStringLiteral(module) || !/^(?:\$lib\/code\/|(?:\.\.\/)+|\.\/)screen\.fixture$/.test(module.text)) return;
  if (imported(call.expression, resolve, 'useScreen', module.text)) return module.text;
}

export function screenBindings(file: ts.SourceFile, tree: Snapshot, resolve: ReturnType<typeof lexicalBindings>,
  { blocked, links }: { blocked: (path: string) => boolean; links: string[] }) {
  const names = new Set<ts.Declaration>();
  if (!links.includes(path) || blocked(path) || !tree.blobs.has(path)) return names;
  const base = path.slice(0, -3);
  if (['', '.js', '.mjs', '.mts', '.jsx', '.tsx', '.json'].some(ext => tree.blobs.has(base + ext))) return names;
  if (createHash('sha256').update(tree.read(path)).digest('hex') !== reviewed) return names;
  for (const statement of file.statements) {
    if (!ts.isVariableStatement(statement) || !(statement.declarationList.flags & ts.NodeFlags.Const)) continue;
    for (const declaration of statement.declarationList.declarations) {
      const source = factory(declaration, resolve);
      if (source && dependencies(file.fileName, 'import ' + JSON.stringify(source), tree.blobs)[0] === path) names.add(declaration);
    }
  }
  return names;
}
