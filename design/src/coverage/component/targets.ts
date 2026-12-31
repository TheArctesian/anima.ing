import ts from 'typescript';
import { closure, dependencies } from '../impact.ts';
import type { Snapshot } from '../revision.ts';
import type { Scenario } from '../scenarios.ts';
import { imported, lexicalBindings, mounts } from './mounts.ts';
import { screenBindings } from './screen.ts';
import { mockChecks } from './mocks.ts';
import { componentDeclarations } from './vitest.ts';

function views(tree: Snapshot, path: string, graph: Map<string, string[]>, checks: ReturnType<typeof mockChecks>) {
  const file = ts.createSourceFile(path, tree.read(path), ts.ScriptTarget.Latest, true);
  const resolve = lexicalBindings(file);
  const blocked = checks(file, resolve);
  const screens = screenBindings(file, tree, resolve, { blocked, links: graph.get(path) ?? [] });
  const byTitle = new Map<string, { line: number; paths: Set<string> }>();
  const rows = componentDeclarations(file, (title, call, body) => {
    if (ts.isFunctionExpression(body.parent) && body.parent.asteriskToken) return;
    const paths = new Set<string>();
    const line = file.getLineAndCharacterOfPosition(call.getStart(file)).line + 1;
    if (!imported(call.expression, resolve, call.expression.getText(file), 'vitest')) return;
    for (const source of mounts(body, resolve, screens)) {
      for (const start of dependencies(path, 'import ' + JSON.stringify(source), tree.blobs)) {
        for (const target of closure(start, graph)) if (!blocked(target)) paths.add(target);
      }
    }
    byTitle.set(title, { line, paths });
  });
  // A repeated full title cannot identify a single assertion in the runner report.
  const seen = new Set<string>();
  for (const row of rows) {
    if (seen.has(row.title)) byTitle.delete(row.title);
    seen.add(row.title);
  }
  return byTitle;
}

export function componentTargets(tree: Snapshot, catalogue: Scenario[], links: Record<string, string[]>) {
  const graph = new Map(Object.entries(links));
  const checks = mockChecks(tree, graph);
  const byPath = new Map<string, ReturnType<typeof views>>();
  const targets = new Map<string, Set<string>>();
  for (const row of catalogue) {
    if (row.kind !== 'component' || row.dynamic) continue;
    const cases = byPath.get(row.path) ?? views(tree, row.path, graph, checks);
    byPath.set(row.path, cases);
    const entry = cases.get(row.title);
    if (entry?.line === row.line && entry.paths.size) targets.set(row.id, entry.paths);
  }
  return targets;
}
