import type { HighlighterCore, ThemedToken } from 'shiki/core';

// Import a grammar only when a block requests it. Never interpolate a user-provided path.
const grammars = {
  typescript: () => import('shiki/langs/typescript.mjs'),
  javascript: () => import('shiki/langs/javascript.mjs'),
  jsx: () => import('shiki/langs/jsx.mjs'),
  tsx: () => import('shiki/langs/tsx.mjs'),
  json: () => import('shiki/langs/json.mjs'),
  jsonc: () => import('shiki/langs/jsonc.mjs'),
  html: () => import('shiki/langs/html.mjs'),
  css: () => import('shiki/langs/css.mjs'),
  scss: () => import('shiki/langs/scss.mjs'),
  svelte: () => import('shiki/langs/svelte.mjs'),
  vue: () => import('shiki/langs/vue.mjs'),
  python: () => import('shiki/langs/python.mjs'),
  rust: () => import('shiki/langs/rust.mjs'),
  go: () => import('shiki/langs/go.mjs'),
  c: () => import('shiki/langs/c.mjs'),
  cpp: () => import('shiki/langs/cpp.mjs'),
  csharp: () => import('shiki/langs/csharp.mjs'),
  java: () => import('shiki/langs/java.mjs'),
  kotlin: () => import('shiki/langs/kotlin.mjs'),
  swift: () => import('shiki/langs/swift.mjs'),
  ruby: () => import('shiki/langs/ruby.mjs'),
  php: () => import('shiki/langs/php.mjs'),
  shellscript: () => import('shiki/langs/shellscript.mjs'),
  powershell: () => import('shiki/langs/powershell.mjs'),
  sql: () => import('shiki/langs/sql.mjs'),
  yaml: () => import('shiki/langs/yaml.mjs'),
  xml: () => import('shiki/langs/xml.mjs'),
  markdown: () => import('shiki/langs/markdown.mjs'),
  toml: () => import('shiki/langs/toml.mjs'),
  docker: () => import('shiki/langs/docker.mjs'),
  graphql: () => import('shiki/langs/graphql.mjs'),
  lua: () => import('shiki/langs/lua.mjs'),
  dart: () => import('shiki/langs/dart.mjs'),
  zig: () => import('shiki/langs/zig.mjs'),
};

const aliases = new Map(Object.entries({
  // Literal descriptor fallbacks keep their original labels and use the bounded JSON grammar.
  'anima-chart-v1': 'json', 'anima-compare-v1': 'json', 'anima-image-v1': 'json', 'anima-gallery-v1': 'json',
  ts: 'typescript', js: 'javascript', mjs: 'javascript', cjs: 'javascript', py: 'python', rb: 'ruby',
  rs: 'rust', golang: 'go', kt: 'kotlin', cs: 'csharp', 'c#': 'csharp', 'c++': 'cpp', hpp: 'cpp', h: 'c',
  sh: 'shellscript', shell: 'shellscript', bash: 'shellscript', zsh: 'shellscript', ps1: 'powershell',
  yml: 'yaml', md: 'markdown', dockerfile: 'docker', gql: 'graphql', htm: 'html', svg: 'xml',
}));

async function create() {
  const [{ createHighlighterCore, createCssVariablesTheme }, { createJavaScriptRegexEngine }] = await Promise.all([
    import('shiki/core'), import('shiki/engine/javascript'),
  ]);
  return createHighlighterCore({
    engine: createJavaScriptRegexEngine(),
    themes: [createCssVariablesTheme({ name: 'anima' })],
    langs: [],
  });
}

let shared: Promise<HighlighterCore> | undefined;
const warmed = new Set<string>();

export async function highlight(text: string, language: string): Promise<ThemedToken[][] | null> {
  const label = language.trim().toLowerCase();
  const lang = aliases.get(label) ?? label;
  if (!text || !Object.hasOwn(grammars, lang) || text.length > 64_000) return null;
  const lines = text.split('\n');
  if (lines.length > 1200 || lines.some(line => line.length > 2000)) return null;
  try {
    const engine = await (shared ??= create());
    if (!engine.getLoadedLanguages().includes(lang)) await engine.loadLanguage(grammars[lang as keyof typeof grammars]());
    // Compile the first scanner before applying the grammar to user text. A cold
    // scanner can spend the first line's time budget compiling patterns on WebKit.
    if (!warmed.has(lang)) {
      engine.codeToTokens('value = 1', { lang, theme: 'anima' });
      warmed.add(lang);
    }
    const { tokens } = engine.codeToTokens(text, { lang, theme: 'anima' });
    // A grammar may normalise line endings. Preserve the exact selectable source.
    if (tokens.length !== lines.length || tokens.some((row, i) => row.map(token => token.content).join('') !== lines[i])) return null;
    return tokens;
  } catch {
    // A missing chunk or an unsupported grammar must never make the source disappear.
    return null;
  }
}
