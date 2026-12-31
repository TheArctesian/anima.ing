import ts from 'typescript';

function callback(node?: ts.Expression): node is ts.ArrowFunction | ts.FunctionExpression {
  return !!node && (ts.isArrowFunction(node) || ts.isFunctionExpression(node));
}

function gated(node: ts.Node): boolean {
  if (ts.isGetAccessorDeclaration(node)) return false;
  if (ts.isReturnStatement(node)) return true;
  if (ts.isIdentifier(node) && ['skip', 'only', 'todo'].includes(node.text)) return true;
  return ts.forEachChild(node, child => gated(child) || undefined) === true;
}

export const componentTests = new Bun.Glob('apps/client/{src/lib,tests}/**/*.test.ts');

// Index declarations only. A component import does not identify which view a case mounts.
export function componentDeclarations(file: ts.SourceFile, observe?: (title: string, call: ts.CallExpression, body: ts.ConciseBody) => void) {
  const names = new Set<string>();
  let importsView = false;
  for (const node of file.statements) {
    if (!ts.isImportDeclaration(node) || !ts.isStringLiteral(node.moduleSpecifier)) continue;
    const clause = node.importClause;
    if (!clause || clause.isTypeOnly) continue;
    if (clause.name && node.moduleSpecifier.text.endsWith('.svelte')) importsView = true;
    const list = clause.namedBindings;
    if (node.moduleSpecifier.text !== 'vitest' || !list || !ts.isNamedImports(list)) continue;
    for (const item of list.elements) {
      if (!item.isTypeOnly && !item.propertyName) names.add(item.name.text);
    }
  }
  const rows: { kind: 'component'; title: string; line: number; dynamic: boolean; captures: number[] }[] = [];
  function collect(statements: ts.NodeArray<ts.Statement>, suite: string[]) {
    for (const statement of statements) {
      if (!ts.isExpressionStatement(statement) || !ts.isCallExpression(statement.expression)) continue;
      const call = statement.expression;
      if (!ts.isIdentifier(call.expression) || !names.has(call.expression.text)) continue;
      const [label, body] = call.arguments;
      if (!label || !ts.isStringLiteralLike(label) || call.arguments.length !== 2) continue;
      if (!callback(body)) continue;
      const title = [...suite, label.text];
      if (call.expression.text === 'describe' && ts.isBlock(body.body) && !body.parameters.length) {
        collect(body.body.statements, title);
      } else if (['it', 'test'].includes(call.expression.text)) {
        const line = file.getLineAndCharacterOfPosition(call.getStart(file)).line + 1;
        const dynamic = gated(body.body);
        observe?.(title.join(' > '), call, body.body);
        rows.push({ kind: 'component', title: title.join(' > '), line, dynamic, captures: [] });
      }
    }
  }
  if (importsView) collect(file.statements, []);
  return rows;
}
