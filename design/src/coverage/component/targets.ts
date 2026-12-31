import ts from 'typescript';
import { closure, dependencies } from '../impact.ts';
import type { Snapshot } from '../revision.ts';
import type { Scenario } from '../scenarios.ts';

// Config and setup dependencies invalidate a run but cannot identify the mounted view.
// Start at runtime Svelte imports, never at the entire test dependency graph.
function views(tree: Snapshot, path: string, graph: Map<string, string[]>) {
  const file = ts.createSourceFile(path, tree.read(path), ts.ScriptTarget.Latest);
  const targets = new Set<string>();
  for (const node of file.statements) {
    if (!ts.isImportDeclaration(node) || !node.importClause?.name || node.importClause.isTypeOnly) continue;
    const specifier = node.moduleSpecifier;
    if (!ts.isStringLiteral(specifier) || !specifier.text.endsWith('.svelte')) continue;
    for (const start of dependencies(path, 'import ' + JSON.stringify(specifier.text), tree.blobs)) {
      for (const target of closure(start, graph)) targets.add(target);
    }
  }
  return targets;
}

export function componentTargets(tree: Snapshot, catalogue: Scenario[], links: Record<string, string[]>) {
  const graph = new Map(Object.entries(links));
  const byPath = new Map<string, Set<string>>();
  const targets = new Map<string, Set<string>>();
  for (const row of catalogue) {
    if (row.kind !== 'component' || row.dynamic) continue;
    const paths = byPath.get(row.path) ?? views(tree, row.path, graph);
    byPath.set(row.path, paths);
    targets.set(row.id, paths);
  }
  return targets;
}
