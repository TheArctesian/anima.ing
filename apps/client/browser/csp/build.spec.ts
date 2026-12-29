import { expect, test } from '@playwright/test';
import { readdirSync, readFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { inlineScripts, inlineScriptHashes } from '../synthetic/inline-scripts';
import { BUILD_FOLDER } from '../synthetic/static-files';
import { builtIndex } from './k7-policy';
import { quotedText } from './quoted-text';

// E-6: the build is read as files, to cover the code paths the browser specs cannot reach (A-2).

function filesUnder(folder: string): string[] {
  return readdirSync(folder, { withFileTypes: true }).flatMap((entry) =>
    entry.isDirectory() ? filesUnder(join(folder, entry.name)) : [join(folder, entry.name)],
  );
}

const FILES = filesUnder(BUILD_FOLDER);
const named = (extension: string): { name: string; text: string }[] =>
  FILES.filter((file) => file.endsWith(extension)).map((file) => ({ name: relative(BUILD_FOLDER, file), text: readFileSync(file, 'utf8') }));

function places(text: string, pattern: RegExp): string[] {
  return [...text.matchAll(new RegExp(pattern.source, `${pattern.flags.replace('g', '')}g`))].map((found) =>
    text.slice(Math.max(0, found.index - 40), found.index + found[0].length + 40),
  );
}

// The minifier writes a global `eval` as `globalThis.eval?.(`; a member of anything else is not the global.
const GLOBAL_CALL = String.raw`(?:^|[^\w$.]|\b(?:globalThis|window|self)\s*\.\s*)`;
const FORBIDDEN_CODE: Record<string, RegExp> = {
  eval: new RegExp(String.raw`${GLOBAL_CALL}eval\s*(?:\?\.\s*)?\(`),
  'Function constructor': new RegExp(String.raw`${GLOBAL_CALL}Function\s*(?:\?\.\s*)?\(`),
  'string timer': /(?<![\w$.])set(?:Timeout|Interval)\s*\(\s*["'`]/,
  'worker or shared worker': /new\s+(?:Shared)?Worker\s*\(/,
  'service worker registration': /serviceWorker\s*\.\s*register\s*\(/,
  'frame element': /createElement\(\s*["'`]i?frame["'`]|<i?frame[\s>]/i,
  // `on…={` is the source of a component shown as text; HTML has no such value.
  'inline handler in markup': /<[a-z][\w-]*\s[^<>`]*\son[a-z]+\s*=(?!\s*\{)/i,
  'inline handler set by script': /setAttribute\(\s*["'`]on[a-z]+["'`]/i,
  'javascript: URL': /["'`]javascript:/i,
};

/** These rules look for calls, so the text of a string is no breach; the others look for markup, which is in strings. */
const CALLS: readonly string[] = ['eval', 'Function constructor', 'string timer', 'worker or shared worker'];

/** What the build may hold, by the code around it. The policy lets a worker start only from a file of this origin. */
const ALLOWED: Record<string, readonly RegExp[]> = {
  // Zod tries `Function` only when `jitless` is not set; `platform/no-eval.ts` sets it, and csp.spec.ts proves that nothing tries.
  'Function constructor': [/\bif\([\w$]+\.jitless\|\|[^{}]*\)return!1;try\{return Function\(``\),!0\}catch/],
  'worker or shared worker': [
    // The reader of attached files: Vite writes the address of a file of the build.
    /new Worker\(new URL\(new URL\(`\.\.\/workers\/[\w.-]+\.js`,import\.meta\.url\)\.href,``\+import\.meta\.url\)/,
    // MapLibre, with the address that `globe.ts` gives it.
    /try\{return new Worker\([\w$]+,\{type:`module`\}\)\}catch\([\w$]+\)\{console\.warn\(`Module worker not supported[^`]*`,[\w$]+\)\}return new Worker\([\w$]+\)\}/,
    // PDF.js, which runs only in that reader; `reader.worker.ts` takes `Worker` away before it reads a file.
    /\.rendererSrc" specified\.`\);let [\w$]+=new Worker\([\w$]+\([\w$]+\),\{type:`module`\}\)/,
    /\{workerSrc:[\w$]+\}=[\w$]+;try\{let [\w$]+=new Worker\([\w$]+\([\w$]+\),\{type:`module`\}\)/,
  ],
};

function breaches(script: string, rule: string, pattern: RegExp): string[] {
  const found = [...script.matchAll(new RegExp(pattern.source, `${pattern.flags.replace('g', '')}g`))];
  if (found.length === 0) return [];
  const quoted = CALLS.includes(rule) ? quotedText(script) : () => false;
  const allowed = (ALLOWED[rule] ?? []).flatMap((each) =>
    [...script.matchAll(new RegExp(each.source, 'g'))].map((place) => [place.index, place.index + place[0].length] as const),
  );
  return found
    .filter(({ index, 0: text }) => {
      const last = index + text.length - 1;
      return !quoted(last) && !allowed.some(([start, end]) => index >= start - 1 && last < end);
    })
    .map(({ index, 0: text }) => script.slice(Math.max(0, index - 40), index + text.length + 40));
}

test("SEC-001: SvelteKit's start script is the only inline script in index.html", () => {
  const scripts = inlineScripts(builtIndex());
  expect(scripts).toHaveLength(1);
  expect(scripts[0]).toMatch(/__sveltekit_\w+ = \{/);
  expect(scripts[0]).toMatch(/kit\.start\(app, element\)/);
  expect(scripts[0]).toMatch(/import\("\/_app\/immutable\/entry\/start\.[\w-]+\.js"\)/);
});

test('SEC-001: every HTML file in the build has only inline scripts that the index.html hashes allow', () => {
  const allowed = new Set(inlineScriptHashes(builtIndex()));
  for (const page of named('.html')) {
    for (const hash of inlineScriptHashes(page.text)) expect(allowed, page.name).toContain(hash);
  }
});

test('SEC-001: no HTML file in the build has an inline event handler or a javascript: URL', () => {
  for (const page of named('.html')) {
    expect(places(page.text, /<[a-z][\w-]*\s[^<>]*\son[a-z]+\s*=/i), page.name).toEqual([]);
    expect(places(page.text, /javascript:/i), page.name).toEqual([]);
  }
});

test('SEC-001: no script in the build evals, makes a worker or a frame, or writes an inline handler', () => {
  const scripts = named('.js');
  expect(scripts.length).toBeGreaterThan(0);
  for (const script of scripts) {
    for (const [rule, pattern] of Object.entries(FORBIDDEN_CODE)) {
      expect(breaches(script.text, rule, pattern), `${rule} in ${script.name}`).toEqual([]);
    }
  }
});

test('SEC-001: the rules above find each breach they name', () => {
  const examples: Record<string, readonly string[]> = {
    eval: ['x=eval("1")', 'eval?.("1")', 'globalThis.eval?.(`1`)', 'window.eval("1")', 'self . eval ("1")'],
    'Function constructor': ['new Function("return 1")', 'self.Function("")', 'globalThis.Function?.("")', 'window.Function("")'],
    'string timer': ['setTimeout(`go()`,0)'],
    'worker or shared worker': ['new Worker(URL.createObjectURL(b))'],
    'service worker registration': ['navigator.serviceWorker.register("/sw.js")'],
    'frame element': ['document.createElement(`iframe`)'],
    'inline handler in markup': ['`<img src="x.png" onerror="go()">`'],
    'inline handler set by script': ['e.setAttribute(`onclick`,"go()")'],
    'javascript: URL': ['a.href="javascript:go()"'],
  };
  for (const [rule, pattern] of Object.entries(FORBIDDEN_CODE)) {
    expect(examples[rule], rule).toBeDefined();
    for (const example of examples[rule] ?? []) expect(breaches(example, rule, pattern), `${rule} in ${example}`).not.toEqual([]);
  }
  const nearMisses = ['a.evaluate(e)', 'isFunction(x)', 'x.isFunction(y)', 'x="|Function(Abstract)?|"', 'x=`eval(1)`', 'a.eval(1)', 'typeof x.importScripts', 'getRegistration("/")', 'button.onclick=go', '`<form onsubmit={go}>`'];
  for (const near of nearMisses) {
    for (const [rule, pattern] of Object.entries(FORBIDDEN_CODE)) expect(breaches(near, rule, pattern), `${rule} on ${near}`).toEqual([]);
  }
});
