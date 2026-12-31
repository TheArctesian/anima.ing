// Scan supported iOS packages' Swift Testing declarations as text. A test source can
// contain several suites, including suites compiled only on the iOS simulator.
// A new iOS package must be visible on its first scan, including nested packages.
export const swiftTests = [new Bun.Glob('apps/desktop/*/ios/**/Tests/**/*.swift')];

// Inside a Swift block comment only nested block delimiters matter, even after //.
function blockEnd(source: string, start: number) {
  const delimiters = /\/\*|\*\//g;
  delimiters.lastIndex = start;
  let depth = 1;
  for (let match = delimiters.exec(source); match; match = delimiters.exec(source)) {
    depth += match[0] === '/*' ? 1 : -1;
    if (!depth) return delimiters.lastIndex;
  }
  return source.length;
}

function tokens(source: string) {
  const pattern = /\/\/[^\n]*|\/\*|"""[\s\S]*?"""|"(?:\\.|[^"\\\n])*"|@?\w+|[{}().]|\n/g;
  const words: { word: string; line: number }[] = [];
  let line = 1;
  for (let match = pattern.exec(source); match; match = pattern.exec(source)) {
    const word = match[0];
    if (word === '/*') pattern.lastIndex = blockEnd(source, pattern.lastIndex);
    if (word.startsWith('/') || word.startsWith('"') || word === '\n') {
      line += source.slice(match.index, pattern.lastIndex).split('\n').length - 1;
    } else words.push({ word, line });
  }
  return words;
}

type Words = ReturnType<typeof tokens>;

function suiteName(words: Words, index: number) {
  let name = words[index + 1]?.word ?? '';
  if (words[index].word === 'extension') {
    while (words[index + 2]?.word === '.' && words[index + 3]) {
      name += '/' + words[index + 3].word;
      index += 2;
    }
  }
  return name;
}

// Attribute arguments can include closures with braces and local functions.
function attributeEnd(words: Words, index: number) {
  if (words[index + 1]?.word !== '(') return index;
  let depth = 1;
  index++;
  while (depth && ++index < words.length) {
    if (words[index].word === '(') depth++;
    if (words[index].word === ')') depth--;
  }
  return index;
}

/** Xcode uses Suite/method() for the testIdentifier, independent of a suite's display label. */
export function swiftDeclarations(source: string) {
  const rows: { kind: 'swift'; title: string; line: number; dynamic: boolean; captures: number[] }[] = [];
  const words = tokens(source);
  const scopes: string[] = [];
  let type = '';
  let testLine = 0;
  for (let index = 0; index < words.length; index++) {
    const { word, line } = words[index];
    const next = words[index + 1]?.word;
    if (['struct', 'class', 'enum', 'extension'].includes(word)) type = suiteName(words, index);
    if (word === '{') {
      scopes.push(type);
      type = '';
      testLine = 0;
    } else if (word === '}') {
      scopes.pop();
      testLine = 0;
    } else if (word === '@Test') {
      testLine = line;
      index = attributeEnd(words, index);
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
