import ts from 'typescript';

// The main gallery builds a few names from literal arrays and factory calls.
// Only interpret string operations used for naming. Keep unknown expressions as gaps.
function literalArray(node: ts.Expression, file: ts.SourceFile): string[] | undefined {
  if (ts.isAsExpression(node) || ts.isParenthesizedExpression(node)) return literalArray(node.expression, file);
  if (ts.isArrayLiteralExpression(node)) {
    const strings = node.elements.filter(ts.isStringLiteralLike);
    return strings.length === node.elements.length ? strings.map((item) => item.text) : undefined;
  }
  if (!ts.isIdentifier(node)) return;
  for (const statement of file.statements) {
    if (!ts.isVariableStatement(statement)) continue;
    const binding = statement.declarationList.declarations.find((item) => item.name.getText() === node.text);
    const initializer = binding?.initializer;
    if (initializer && (ts.isAsExpression(initializer) || ts.isArrayLiteralExpression(initializer))) {
      const value = ts.isAsExpression(initializer) ? initializer.expression : initializer;
      if (ts.isArrayLiteralExpression(value)) return literalArray(value, file);
    }
  }
}

function fill(name: ts.Expression, variable: string, value: string): string | undefined {
  if (!ts.isTemplateExpression(name) || name.templateSpans.length !== 1) return;
  const { expression, literal } = name.templateSpans[0];
  const operation = expression.getText();
  let middle: string;
  if (operation === variable) middle = value;
  else if (operation === variable + '.toLowerCase()') middle = value.toLowerCase();
  else if (operation === variable + ".toLowerCase().replaceAll(' ', '-')") middle = value.toLowerCase().replaceAll(' ', '-');
  else return;
  return name.head.text + middle + literal.text;
}

function factoryCalls(file: ts.SourceFile, factory: ts.FunctionDeclaration, name: ts.Expression): string[] {
  const values: string[] = [];
  const variable = factory.parameters[0]?.name.getText();
  if (!factory.name || !variable) return values;
  const target = factory.name.text;
  function scan(node: ts.Node): void {
    node.forEachChild(scan);
    if (!ts.isCallExpression(node)) return;
    const first = node.arguments[0];
    const called = node.expression;
    if (!first) return;
    if (called.getText() === target) {
      values.push(ts.isStringLiteralLike(first) ? fill(name, variable, first.text) ?? name.getText() : name.getText());
    } else if (ts.isPropertyAccessExpression(called) && called.name.text === 'map' && first.getText() === target) {
      const items = literalArray(called.expression, file);
      if (!items) values.push(name.getText());
      else for (const item of items) values.push(fill(name, variable, item) ?? name.getText());
    }
  }
  scan(file);
  return values;
}

function names(name: ts.Expression, file: ts.SourceFile): string[] {
  if (ts.isStringLiteralLike(name)) return [name.text];
  for (let parent = name.parent; parent; parent = parent.parent) {
    if (ts.isFunctionDeclaration(parent)) return factoryCalls(file, parent, name);
    if (!ts.isArrowFunction(parent) || !ts.isCallExpression(parent.parent)) continue;
    const called = parent.parent.expression;
    const variable = parent.parameters[0]?.name.getText();
    if (!variable || !ts.isPropertyAccessExpression(called) || called.name.text !== 'map') continue;
    return (literalArray(called.expression, file) ?? []).map((item) => fill(name, variable, item) ?? name.getText());
  }
  return [];
}

function isShot(node: ts.ObjectLiteralExpression): boolean {
  if (!ts.isArrayLiteralExpression(node.parent)) return false;
  let list = node.parent.parent;
  if (ts.isAsExpression(list)) list = list.parent;
  return ts.isVariableDeclaration(list) && ['SHOTS', 'PICTURES'].includes(list.name.getText());
}

function screenName(node: ts.ObjectLiteralExpression, design: boolean): ts.Expression | undefined {
  const fields = node.properties.filter(ts.isPropertyAssignment);
  if (!isShot(node) && !fields.some((field) => field.name.getText() === (design ? 'path' : 'open'))) return;
  return fields.find((field) => ['name', 'key'].includes(field.name.getText()))?.initializer;
}

interface Screen {
  title: string;
  line: number;
  dynamic: boolean;
  captures: number[];
}

function routeStates(node: ts.Node, file: ts.SourceFile) {
  const outer = ts.findAncestor(node, ts.isArrowFunction);
  const nested = outer && ts.isCallExpression(outer.parent) ? outer.parent.expression : undefined;
  return nested && ts.isPropertyAccessExpression(nested) && nested.name.text === 'flatMap'
    ? literalArray(nested.expression, file) : undefined;
}

// The design board declares groups of named paths in routes({...}) and Object.entries({...}).
function routeNames(node: ts.CallExpression, file: ts.SourceFile): Screen[] {
  const [input] = node.arguments;
  if (!input || !['routes', 'Object.entries'].includes(node.expression.getText())) return [];
  const record = ts.isAsExpression(input) ? input.expression : input;
  if (!ts.isObjectLiteralExpression(record)) return [];
  const map = node.parent.parent;
  const states = routeStates(node, file);
  const pattern = states && ts.isCallExpression(map) ? map.arguments[0]?.getText().match(/name:\s*`([^`]+)`/)?.[1] : undefined;
  if (node.expression.getText() === 'Object.entries' && !ts.isCallExpression(map)) return [];
  return record.properties.filter(ts.isPropertyAssignment).flatMap(({ name }) => {
    const title = ts.isStringLiteralLike(name) ? name.text : name.getText();
    const line = file.getLineAndCharacterOfPosition(name.getStart()).line + 1;
    if (!states) return [{ title, line, dynamic: false, captures: [] }];
    return states.map((state) => {
      const expanded = pattern?.replaceAll('${hub}', state).replaceAll('${name}', title);
      return { title: expanded ?? title, line, dynamic: !expanded || expanded.includes('${'), captures: [] };
    });
  });
}

export function screenNames(file: ts.SourceFile): Screen[] {
  const rows: Screen[] = [];
  const design = file.fileName.endsWith('/design/capture.ts');
  function scan(node: ts.Node): void {
    node.forEachChild(scan);
    if (design && ts.isCallExpression(node) && ts.findAncestor(node, (item) => ts.isVariableDeclaration(item) && item.name.getText() === 'VIEWS')) {
      rows.push(...routeNames(node, file));
    }
    if (!ts.isObjectLiteralExpression(node)) return;
    const name = screenName(node, design);
    if (!name) return;
    const line = file.getLineAndCharacterOfPosition(name.getStart()).line + 1;
    const labels = names(name, file);
    if (labels.length === 0) labels.push(name.getText());
    for (const title of labels) rows.push({ title, line, dynamic: title === name.getText(), captures: [] });
  }
  scan(file);
  return rows;
}
