import ts from 'typescript';

// Bind only the provided source. Never resolve or evaluate imports from a preview.
export function lexicalBindings(file: ts.SourceFile) {
  const host: ts.CompilerHost = {
    getSourceFile: path => path === file.fileName ? file : undefined,
    getDefaultLibFileName: () => '', getCurrentDirectory: () => '', getCanonicalFileName: name => name,
    useCaseSensitiveFileNames: () => true, getNewLine: () => '\n', writeFile: () => undefined,
    fileExists: () => false, readFile: () => undefined,
  };
  const checker = ts.createProgram([file.fileName], { noLib: true, noResolve: true, types: [] }, host).getTypeChecker();
  const written = new Set<ts.Symbol>();
  function collect(node: ts.Node, left = false): void {
    if (left && ts.isIdentifier(node)) {
      const symbol = checker.getSymbolAtLocation(node);
      if (symbol) written.add(symbol);
    }
    if (ts.isBinaryExpression(node) && node.operatorToken.kind >= ts.SyntaxKind.FirstAssignment &&
        node.operatorToken.kind <= ts.SyntaxKind.LastAssignment) {
      collect(node.left, true);
      collect(node.right);
    } else if (ts.isForOfStatement(node) || ts.isForInStatement(node)) {
      collect(node.initializer, true);
      collect(node.expression);
      collect(node.statement);
    } else node.forEachChild(child => collect(child, left));
  }
  collect(file);
  // Only mutation guards may inspect the original binding of a written name.
  // No call or mount may rely on it to grant coverage.
  return (id: ts.Identifier, purpose?: 'mutation') => {
    const symbol = checker.getSymbolAtLocation(id);
    const declarations = symbol && (purpose === 'mutation' || !written.has(symbol)) ? symbol.declarations : undefined;
    return declarations?.length === 1 ? declarations[0] : undefined;
  };
}

type Resolve = ReturnType<typeof lexicalBindings>;

export function imported(node: ts.Node, resolve: Resolve, name: string, from: string) {
  if (!ts.isIdentifier(node)) return false;
  const declaration = resolve(node);
  if (!declaration || !ts.isImportSpecifier(declaration) || declaration.isTypeOnly) return false;
  const clause = declaration.parent.parent;
  const module = clause.parent.moduleSpecifier;
  return !clause.isTypeOnly && ts.isStringLiteral(module) && module.text === from &&
    (declaration.propertyName ?? declaration.name).text === name;
}

function helper(node: ts.Declaration) {
  if (ts.isFunctionDeclaration(node) && !node.asteriskToken) return node.body;
  if (!ts.isVariableDeclaration(node) || !ts.isVariableDeclarationList(node.parent) ||
      !(node.parent.flags & ts.NodeFlags.Const)) return;
  const fn = node.initializer;
  if (fn && (ts.isArrowFunction(fn) || ts.isFunctionExpression(fn)) && !fn.asteriskToken) return fn.body;
}

function completed(body: ts.ConciseBody, call: ts.CallExpression) {
  const fn = body.parent;
  if (!ts.isFunctionLike(fn) || !(ts.getCombinedModifierFlags(fn) & ts.ModifierFlags.Async)) return true;
  return ts.isAwaitExpression(call.parent);
}

function mountedView(call: ts.CallExpression, resolve: Resolve, screen: boolean) {
  if (!screen && !imported(call.expression, resolve, 'mount', 'svelte')) return;
  const arg = call.arguments[0];
  if (!arg) return;
  const id = ts.isExpressionWithTypeArguments(arg) ? arg.expression : arg;
  if (!ts.isIdentifier(id)) return;
  const view = resolve(id);
  if (!view || !ts.isImportClause(view) || view.isTypeOnly || !view.name) return;
  const specifier = view.parent.moduleSpecifier;
  if (ts.isStringLiteral(specifier) && specifier.text.endsWith('.svelte')) return specifier.text;
}

function earlyReturn(node: ts.Node): boolean {
  if (ts.isFunctionLike(node)) return false;
  return ts.isReturnStatement(node) || ts.forEachChild(node, n => earlyReturn(n) || undefined) === true;
}

// Conservative straight-line calls only. A callback, conditional or reference to a
// helper is not a mount. Unsupported patterns stay unbound until independently proven.
export function mounts(body: ts.ConciseBody, resolve: Resolve, screens: ReadonlySet<ts.Declaration>) {
  const roots = new Set<string>();
  const seen = new Set<ts.ConciseBody>();
  function expression(node?: ts.Expression) {
    if (!node) return;
    if (ts.isAwaitExpression(node) || ts.isParenthesizedExpression(node)) return expression(node.expression);
    if (ts.isBinaryExpression(node) && node.operatorToken.kind === ts.SyntaxKind.EqualsToken) return expression(node.right);
    if (!ts.isCallExpression(node) || ts.isOptionalChain(node)) return;
    for (const arg of node.arguments) expression(arg);
    if (!ts.isIdentifier(node.expression)) return;
    const fn = resolve(node.expression);
    if (!fn) return;
    const nested = helper(fn);
    if (nested && completed(nested, node)) visit(nested);
    const source = mountedView(node, resolve, screens.has(fn));
    if (source) roots.add(source);
  }
  function visit(block: ts.ConciseBody) {
    if (seen.has(block)) return;
    seen.add(block);
    if (!ts.isBlock(block)) return expression(block);
    for (const statement of block.statements) {
      if (ts.isExpressionStatement(statement)) expression(statement.expression);
      else if (ts.isVariableStatement(statement)) {
        for (const declaration of statement.declarationList.declarations) expression(declaration.initializer);
      } else if (ts.isForOfStatement(statement) && !earlyReturn(statement)) continue;
      else if (!ts.isFunctionDeclaration(statement)) {
        if (ts.isReturnStatement(statement)) expression(statement.expression);
        break;
      }
    }
  }
  visit(body);
  return roots;
}
