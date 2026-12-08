#!/usr/bin/env bun
// Fails unless each patch file of `patchedDependencies` in package.json is in the hub image
// before the first `bun install` of the stage that runs it. The release 0.8.34 failed because
// the web stage of deploy/hub/Dockerfile installed before it copied apps/client/patches.
//
//   bun deploy/bin/docker-patches-check.ts [package.json] [Dockerfile]
//
// The check reads the Dockerfile as text. It follows stages (FROM), line continuations and
// the JSON form of COPY. A COPY with --from takes no file from the build context. The check
// also reads the ignore file of the Dockerfile (<Dockerfile>.dockerignore), so that a patch
// file that the ignore file removes is a failure. The gates run this check in their quality
// group, on each push.

import { existsSync, readFileSync } from "node:fs";
import { join, posix } from "node:path";

export interface Violation {
  path: string;
  signal: string;
  detail: string;
}

interface Copy {
  stage: string;
  sources: string[];
  dest: string;
  order: number;
}

interface Instruction {
  stage: string;
  keyword: string;
  args: string;
  order: number;
}

const DEFAULT_MANIFEST = "package.json";
const DEFAULT_DOCKERFILE = "deploy/hub/Dockerfile";

/** The logical lines of a Dockerfile: comments removed, continuations joined. */
export function logicalLines(text: string): string[] {
  const lines: string[] = [];
  let pending = "";
  let escape = "\\";
  for (const raw of text.split(/\r?\n/)) {
    if (pending === "" && /^\s*#\s*escape\s*=\s*`\s*$/.test(raw)) escape = "`";
    if (/^\s*#/.test(raw) && pending === "") continue;
    const trimmed = raw.replace(/\s+$/, "");
    if (trimmed.endsWith(escape)) {
      pending += `${trimmed.slice(0, -1)} `;
      continue;
    }
    lines.push(pending + trimmed);
    pending = "";
  }
  if (pending !== "") lines.push(pending);
  return lines.map((line) => line.trim()).filter((line) => line !== "");
}

export function instructions(text: string): Instruction[] {
  const result: Instruction[] = [];
  let stage = "";
  let stages = 0;
  logicalLines(text).forEach((line, order) => {
    const match = /^([A-Za-z]+)\s*(.*)$/.exec(line);
    if (match === null) return;
    const keyword = (match[1] ?? "").toUpperCase();
    const args = (match[2] ?? "").trim();
    if (keyword === "FROM") {
      const named = /\s+as\s+(\S+)\s*$/i.exec(` ${args}`);
      stages += 1;
      stage = named?.[1] ?? String(stages - 1);
    }
    result.push({ stage, keyword, args, order });
  });
  return result;
}

function splitArguments(args: string): { flags: string[]; words: string[] } {
  const flags: string[] = [];
  let words: string[];
  if (args.startsWith("[")) {
    try {
      words = JSON.parse(args) as string[];
    } catch {
      words = [];
    }
  } else {
    words = (args.match(/"[^"]*"|'[^']*'|\S+/g) ?? []).map((word) => word.replace(/^["']|["']$/g, ""));
  }
  const kept = words.filter((word) => {
    if (word.startsWith("--")) {
      flags.push(word);
      return false;
    }
    return true;
  });
  return { flags, words: kept };
}

export function copies(list: Instruction[]): Copy[] {
  const result: Copy[] = [];
  for (const item of list) {
    if (item.keyword !== "COPY") continue;
    const { flags, words } = splitArguments(item.args);
    if (flags.some((flag) => flag.startsWith("--from"))) continue;
    if (words.length < 2) continue;
    result.push({ stage: item.stage, sources: words.slice(0, -1), dest: words[words.length - 1] ?? "", order: item.order });
  }
  return result;
}

function clean(path: string): string {
  let value = path.replace(/^\.\//, "").replace(/^\/+/, "");
  value = posix.normalize(value);
  return value.replace(/\/+$/, "");
}

/** The path of `file` inside the image after `copy`, or null when the copy does not take it. */
export function placedBy(copy: Copy, file: string): string | null {
  const target = clean(file);
  const destIsDir = copy.dest.endsWith("/") || copy.dest === "." || copy.dest === "./" || copy.sources.length > 1;
  for (const source of copy.sources) {
    if (/[*?[]/.test(source)) {
      if (new Bun.Glob(clean(source)).match(target)) {
        return clean(posix.join(copy.dest, posix.basename(target)));
      }
      continue;
    }
    const from = clean(source);
    if (from === target) {
      return destIsDir ? clean(posix.join(copy.dest, posix.basename(target))) : clean(copy.dest);
    }
    if (from === "." || target.startsWith(`${from}/`)) {
      const rest = from === "." ? target : target.slice(from.length + 1);
      return clean(posix.join(copy.dest, rest));
    }
  }
  return null;
}

interface IgnoreRule {
  negated: boolean;
  pattern: string;
}

export function ignoreRules(text: string): IgnoreRule[] {
  return text
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter((line) => line !== "" && !line.startsWith("#"))
    .map((line) => (line.startsWith("!") ? { negated: true, pattern: clean(line.slice(1)) } : { negated: false, pattern: clean(line) }));
}

function ruleMatches(pattern: string, path: string): boolean {
  if (pattern === "" || pattern === ".") return true;
  const glob = new Bun.Glob(pattern);
  if (glob.match(path)) return true;
  // A pattern that names a directory also removes what is in it.
  const parts = path.split("/");
  for (let index = 1; index < parts.length; index += 1) {
    if (glob.match(parts.slice(0, index).join("/"))) return true;
  }
  return !pattern.includes("/") && new Bun.Glob(`**/${pattern}`).match(path);
}

export function excludedFromContext(rules: IgnoreRule[], path: string): boolean {
  let excluded = false;
  for (const rule of rules) {
    if (ruleMatches(rule.pattern, path)) excluded = !rule.negated;
  }
  return excluded;
}

export function patchedFiles(manifest: string): string[] {
  const parsed = JSON.parse(manifest) as { patchedDependencies?: Record<string, string> };
  return Object.values(parsed.patchedDependencies ?? {}).map(clean);
}

export function check(manifestText: string, dockerfileText: string, ignoreText: string | null, dockerfilePath = DEFAULT_DOCKERFILE): Violation[] {
  const violations: Violation[] = [];
  const patches = patchedFiles(manifestText);
  if (patches.length === 0) return violations;
  const list = instructions(dockerfileText);
  const allCopies = copies(list);
  const installs = list.filter((item) => item.keyword === "RUN" && /\bbun\s+(install|i|ci)\b/.test(item.args));
  const stages = [...new Set(installs.map((item) => item.stage))];
  if (stages.length === 0) {
    return [{ path: dockerfilePath, signal: "no-bun-install", detail: "no stage runs `bun install`, so no stage can take the patch files" }];
  }
  const rules = ignoreText === null ? [] : ignoreRules(ignoreText);
  for (const patch of patches) {
    if (excludedFromContext(rules, patch)) {
      violations.push({ path: `${dockerfilePath}.dockerignore`, signal: "patch-excluded", detail: `the build context does not hold ${patch}` });
    }
  }
  for (const stage of stages) {
    const first = installs.find((item) => item.stage === stage);
    if (first === undefined) continue;
    const before = allCopies.filter((copy) => copy.stage === stage && copy.order < first.order);
    // Files copied from an earlier stage into this one are placed by COPY --from, which `copies` drops.
    const fromStages = list.filter((item) => item.keyword === "COPY" && item.stage === stage && item.order < first.order && /--from=/.test(item.args));
    for (const patch of patches) {
      const direct = before.some((copy) => placedBy(copy, patch) === patch);
      const viaStage = fromStages.some((item) => {
        const { words } = splitArguments(item.args);
        const source = words.length >= 2 ? clean(words[0] ?? "") : "";
        const dest = words[words.length - 1] ?? "";
        const mapped = source === patch ? clean(dest) : source !== "" && patch.startsWith(`${source}/`) ? clean(posix.join(dest, patch.slice(source.length + 1))) : null;
        return mapped === patch;
      });
      if (direct || viaStage) continue;
      const later = allCopies.some((copy) => copy.stage === stage && copy.order > first.order && placedBy(copy, patch) !== null);
      const reason = later ? "is copied only after the first `bun install`" : "is not copied into this stage before the first `bun install`";
      violations.push({ path: dockerfilePath, signal: "patch-not-copied", detail: `stage ${stage}: ${patch} ${reason}; copy it before \`bun install\`` });
    }
  }
  return violations;
}

function main(argv: string[]): number {
  const root = join(import.meta.dir, "..", "..");
  const at = (path: string): string => (path.startsWith("/") ? path : join(root, path));
  const manifestPath = argv[0] ?? DEFAULT_MANIFEST;
  const dockerfilePath = argv[1] ?? DEFAULT_DOCKERFILE;
  const ignorePath = `${dockerfilePath}.dockerignore`;
  const ignore = existsSync(at(ignorePath)) ? readFileSync(at(ignorePath), "utf8") : existsSync(join(root, ".dockerignore")) ? readFileSync(join(root, ".dockerignore"), "utf8") : null;
  const violations = check(readFileSync(at(manifestPath), "utf8"), readFileSync(at(dockerfilePath), "utf8"), ignore, dockerfilePath);
  for (const violation of violations) {
    console.error(`${violation.path}: ${violation.signal} ${violation.detail}`);
  }
  if (violations.length > 0) {
    console.error(`docker-patches: ${violations.length} violation(s)`);
    return 1;
  }
  console.log("docker-patches: ok");
  return 0;
}

if (import.meta.main) {
  process.exit(main(process.argv.slice(2)));
}
