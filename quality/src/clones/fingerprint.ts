import { stripComments } from "../lexing.ts";

/** Grams of this many tokens, and windows of this many grams (winnowing, Schleimer, Wilkerson and Aiken, 2003). */
const GRAM = 12;
const WINDOW = 8;
const MULTIPLIER = 0x9e3779b1;

const KEYWORDS = new Set(
  (
    "as async await break case catch class const continue crate default defer do dyn else enum export extends " +
    "false fn for from func function go if impl import in interface let loop match mod move mut new null of " +
    "package pub range ref return select static struct super switch trait true try type typeof " +
    "undefined unsafe use var void where while yield " +
    "bool char f32 f64 i8 i16 i32 i64 isize u8 u16 u32 u64 usize str string number boolean any unknown never " +
    "int int32 int64 uint byte rune"
  ).split(" "),
);

const OPERATORS = String.raw`::|->|==|!=|<=|>=|&&|\|\||\.\.\.|\.\.=|\.\.|\+=|-=|\*=|/=|\?\?|\?\.|:=|<-`;
const RUST_LITERAL = String.raw`b?"(?:\\.|[^"\\])*"|'(?:\\.[^']*|[^\\'])'`;
const SCRIPT_LITERAL = String.raw`"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|` + "`[^`]*`";
const REST = String.raw`|\d[\w.]*|[A-Za-z_$][\w$]*|${OPERATORS}|\S`;
const RUST_TOKEN = new RegExp(RUST_LITERAL + REST, "g");
const SCRIPT_TOKEN = new RegExp(SCRIPT_LITERAL + REST, "g");

const RUST_DOC_LINE = /^[ \t]*\/\/[/!](?!\/).*$/gm;
/** A list of imports names what a file uses, not what it does: two files may share it without sharing behaviour. */
const IMPORT_LINE = /^import\b.*\bfrom\s+["'][^"']+["'];?[ \t]*$/gm;
const RUST_ATTRIBUTE = /#!?\[(?:"(?:\\.|[^"\\])*"|[^\]\n"])*\]/g;

/** Pygments reads a Rust doc line as a string and an attribute as a comment; the same here. */
function readableCode(text: string, extension: string): string {
  if (extension !== ".rs") return stripComments(text, extension).replace(IMPORT_LINE, "");
  return stripComments(text.replace(RUST_DOC_LINE, '""'), extension).replace(RUST_ATTRIBUTE, "");
}

/** Names become `N`, literals `L`; keywords and punctuation stay, so a renamed copy still matches. */
export function tokenize(text: string, extension: string): string[] {
  const code = readableCode(text, extension);
  const pattern = extension === ".rs" ? RUST_TOKEN : SCRIPT_TOKEN;
  return Array.from(code.matchAll(pattern), ([token]) => {
    const first = token.charAt(0);
    if (/\d/.test(first) || (/["'`]/.test(first) && token.length > 1) || token.startsWith('b"')) return "L";
    if (/[A-Za-z_$]/.test(first)) return KEYWORDS.has(token) ? token : "N";
    return token;
  });
}

/** FNV-1a: the same text gives the same number in each process (the Python original needed PYTHONHASHSEED=0). */
function hashText(text: string): number {
  let hash = 0x811c9dc5;
  for (let at = 0; at < text.length; at++) {
    hash = Math.imul(hash ^ text.charCodeAt(at), 0x01000193) >>> 0;
  }
  return hash;
}

function gramHashes(tokens: string[]): number[] {
  const hashes = tokens.map(hashText);
  const grams: number[] = [];
  for (let start = 0; start + GRAM <= hashes.length; start++) {
    let gram = 0;
    for (let at = start; at < start + GRAM; at++) {
      gram = (Math.imul(gram, MULTIPLIER) + (hashes[at] ?? 0)) >>> 0;
    }
    grams.push(gram);
  }
  return grams;
}

/** The smallest hash of each window, the leftmost on a tie, once for each place. */
export function winnow(hashes: number[]): Set<number> {
  if (hashes.length < WINDOW) return new Set(hashes);
  const chosen = new Set<number>();
  let lastPlace = -1;
  for (let start = 0; start + WINDOW <= hashes.length; start++) {
    let place = start;
    for (let at = start + 1; at < start + WINDOW; at++) {
      if ((hashes[at] ?? 0) < (hashes[place] ?? 0)) place = at;
    }
    if (place !== lastPlace) chosen.add(hashes[place] ?? 0);
    lastPlace = place;
  }
  return chosen;
}

export function fingerprints(text: string, extension: string): Set<number> {
  return winnow(gramHashes(tokenize(text, extension)));
}
