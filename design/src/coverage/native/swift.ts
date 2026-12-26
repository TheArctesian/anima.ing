// Scan supported iOS packages' Swift Testing declarations as text. A test source can
// contain several suites, including suites compiled only on the iOS simulator.
export const swiftTests = [
  new Bun.Glob('apps/desktop/remote-display/ios/Display/Tests/**/*.swift'),
  new Bun.Glob('apps/desktop/remote-display/ios/Engine/Tests/**/*.swift'),
  new Bun.Glob('apps/desktop/workspace-preview/ios/Tests/**/*.swift'),
  new Bun.Glob('apps/desktop/account-session/ios/Tests/**/*.swift'),
];

function tokens(source: string) {
  const code = source.replace(/\/\/[^\n]*|\/\*[\s\S]*?\*\/|"""[\s\S]*?"""|"(?:\\.|[^"\\\n])*"/g,
    text => text.replace(/[^\n]/g, ' '));
  return code.split('\n').flatMap((text, index) => (text.match(/@?\w+|[{}()]/g) ?? [])
    .map(word => ({ word, line: index + 1 })));
}

/** Xcode uses Suite/method() for the testIdentifier, independent of a suite's display label. */
export function swiftDeclarations(source: string) {
  const rows: { kind: 'swift'; title: string; line: number; dynamic: boolean; captures: number[] }[] = [];
  const words = tokens(source);
  const scopes: string[] = [];
  let type = '';
  let testLine = 0;
  for (const [index, { word, line }] of words.entries()) {
    const next = words[index + 1]?.word;
    if (['struct', 'class', 'enum', 'extension'].includes(word)) type = next ?? '';
    if (word === '{') {
      scopes.push(type);
      type = '';
      testLine = 0;
    } else if (word === '}') {
      scopes.pop();
      testLine = 0;
    } else if (word === '@Test') {
      testLine = line;
    } else if (testLine && word === 'func' && next && words[index + 2]?.word === '(') {
      const title = [...scopes.filter(Boolean), next + '()'].join('/');
      // An argument list needs a runtime listing to distinguish concrete inputs.
      const dynamic = words[index + 3]?.word !== ')';
      rows.push({ kind: 'swift', title, line: testLine, dynamic, captures: [] });
      testLine = 0;
    }
  }
  return rows;
}
