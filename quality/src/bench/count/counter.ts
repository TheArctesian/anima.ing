// The counter of the run "faster and smaller": code lines for each lane, product, test and the rest apart.
import { countCodeLines, stripComments } from "../../lexing.ts";
import { globToRegExp } from "../../glob.ts";
import { extensionOf } from "../../source.ts";

export const LANES = ["hub", "client", "cli", "machine", "workspace", "harness"] as const;
export type Lane = (typeof LANES)[number];
export const KINDS = ["product", "test", "rest"] as const;
export type Kind = (typeof KINDS)[number];

export interface Tally {
  product: number;
  test: number;
  rest: number;
  files: number;
}

export type Count = Record<Lane, Tally>;

const LANE_GLOBS: [Lane, string[]][] = [
  ["harness", ["quality/src/bench/**", "quality/tests/bench/**"]],
  ["hub", ["crates/hub/**", "crates/anima-database/**", "crates/anima-gateway/**", "crates/guac-protocol/**", "crates/session-relay/**", "crates/session-video/**"]],
  ["client", ["apps/client/**", "apps/desktop/**", "design/**"]],
  ["cli", ["crates/anima-cli/**"]],
  ["machine", ["crates/daemon/**", "crates/daemon-core/**", "crates/anima-os-*/**", "link/**"]],
];
const LANE_PATTERNS = LANE_GLOBS.map(([lane, globs]) => [lane, globs.map(globToRegExp)] as const);

/** Files the charter leaves out: the documents and the lock files. */
const LEFT_OUT = [/^docs\//, /(^|\/)(Cargo\.lock|bun\.lock|bun\.lockb|package-lock\.json|yarn\.lock|go\.sum|flake\.lock|Package\.resolved|gradle\.lockfile)$/];

const CODE_EXTENSIONS = new Set([
  ".rs", ".ts", ".js", ".mjs", ".cjs", ".svelte", ".go", ".css", ".py", ".nix", ".sh", ".bash", ".swift", ".kt",
  ".kts", ".gradle", ".cpp", ".c", ".h", ".hpp", ".ps1", ".pl", ".graphql", ".sql", ".html", ".qml",
]);

const TEST_PATH = [
  /(^|\/)(tests?|e2e|testdata|__tests__|fixtures)\//,
  /(^|\/)tests?\.rs$/,
  /_tests?\.rs$/,
  /\.(test|spec)\.[cm]?[jt]s$/,
  /_test\.go$/,
  /(^|\/)test_[^/]*\.py$/,
  /_test\.py$/,
];

export function laneOf(path: string): Lane {
  const hit = LANE_PATTERNS.find(([, patterns]) => patterns.some((pattern) => pattern.test(path)));
  return hit ? hit[0] : "workspace";
}

export function isCounted(path: string, generated: RegExp[]): boolean {
  if (LEFT_OUT.some((pattern) => pattern.test(path))) return false;
  return !generated.some((pattern) => pattern.test(path));
}

export function isTestPath(path: string): boolean {
  return TEST_PATH.some((pattern) => pattern.test(path));
}

const CFG_TEST = /#\[cfg\((?:all\()?test\b[^\]]*\]/g;

/** Lines of `#[cfg(test)]` items in a Rust file (a module, a function or an impl with its body). */
export function inlineRustTestLines(text: string): number {
  const blanked = stripComments(text, ".rs", true);
  const codeByLine = stripComments(text, ".rs").split("\n");
  const starts = [0];
  for (let at = blanked.indexOf("\n"); at !== -1; at = blanked.indexOf("\n", at + 1)) starts.push(at + 1);
  const lineAt = (offset: number): number => {
    let low = 0;
    let high = starts.length - 1;
    while (low < high) {
      const middle = (low + high + 1) >> 1;
      if ((starts[middle] ?? 0) <= offset) low = middle;
      else high = middle - 1;
    }
    return low;
  };
  let lines = 0;
  let searchFrom = 0;
  for (const match of blanked.matchAll(CFG_TEST)) {
    if (match.index < searchFrom) continue;
    const end = itemEnd(blanked, match.index + match[0].length);
    const item = codeByLine.slice(lineAt(match.index), lineAt(end) + 1);
    lines += item.filter((line) => line.trim() !== "").length;
    searchFrom = end;
  }
  return lines;
}

function itemEnd(code: string, from: number): number {
  const semicolon = code.indexOf(";", from);
  const brace = code.indexOf("{", from);
  if (brace === -1 || (semicolon !== -1 && semicolon < brace)) return semicolon === -1 ? code.length : semicolon + 1;
  let depth = 0;
  for (let at = brace; at < code.length; at++) {
    if (code.charAt(at) === "{") depth++;
    else if (code.charAt(at) === "}") {
      depth--;
      if (depth === 0) return at + 1;
    }
  }
  return code.length;
}

export function emptyCount(): Count {
  const entries = LANES.map((lane) => [lane, { product: 0, test: 0, rest: 0, files: 0 }] as const);
  return Object.fromEntries(entries) as Count;
}

/** Add one file to the count: its code lines go to product, test or the rest of its lane. */
export function addFile(count: Count, path: string, text: string): void {
  const tally = count[laneOf(path)];
  const extension = extensionOf(path);
  const lines = countCodeLines(text, extension);
  tally.files++;
  if (!CODE_EXTENSIONS.has(extension)) tally.rest += lines;
  else if (isTestPath(path)) tally.test += lines;
  else if (extension === ".rs") {
    const test = inlineRustTestLines(text);
    tally.test += test;
    tally.product += lines - test;
  } else tally.product += lines;
}

export function totals(count: Count, lanes: readonly Lane[] = LANES.filter((lane) => lane !== "harness")): Tally {
  const sum = { product: 0, test: 0, rest: 0, files: 0 };
  for (const lane of lanes) {
    for (const key of [...KINDS, "files"] as const) sum[key] += count[lane][key];
  }
  return sum;
}

export function table(count: Count): string {
  const rows = [...LANES.map((lane) => [lane, count[lane]] as const), ["total (no harness)", totals(count)] as const];
  const lines = ["lane                product     test     rest    files", ...rows.map(([name, tally]) =>
    `${name.padEnd(18)} ${[tally.product, tally.test, tally.rest, tally.files].map((n) => String(n).padStart(8)).join(" ")}`)];
  return lines.join("\n");
}
