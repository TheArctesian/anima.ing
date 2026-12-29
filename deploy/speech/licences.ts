// The licence texts of the Rust packages in `anima-speech`, from the sources that cargo built it from.
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";

interface Package { id: string; name: string; version: string; license: string | null; source: string | null; manifest_path: string }
interface Node { id: string; deps: { pkg: string; dep_kinds: { kind: string | null }[] }[] }
export interface Metadata { packages: Package[]; resolve: { nodes: Node[] } }

const LICENCE_FILE = /^(licen[sc]e|copying|notice|unlicense)/i;

/** The packages that go into `program`: no package that only a test or a build script uses. */
export function packagesOf(program: string, metadata: Metadata): Package[] {
  const packages = new Map(metadata.packages.map((each) => [each.id, each]));
  const nodes = new Map(metadata.resolve.nodes.map((each) => [each.id, each]));
  const found = new Set<string>();
  const left = metadata.packages.filter((each) => each.name === program).map((each) => each.id);
  for (let id = left.pop(); id !== undefined; id = left.pop()) {
    if (found.has(id)) continue;
    found.add(id);
    for (const dependency of nodes.get(id)?.deps ?? []) {
      if (dependency.dep_kinds.some(({ kind }) => kind === null)) left.push(dependency.pkg);
    }
  }
  return [...found]
    .flatMap((id) => packages.get(id) ?? [])
    .filter((each) => each.source !== null)
    .sort((a, b) => (`${a.name} ${a.version}` < `${b.name} ${b.version}` ? -1 : 1));
}

export const section = (title: string, text: string): string => `${"=".repeat(100)}\n${title}\n${"=".repeat(100)}\n\n${text.trim()}\n\n`;

function textsIn(folder: string): [string, string][] {
  return readdirSync(folder, { withFileTypes: true })
    .filter((entry) => entry.isFile() && LICENCE_FILE.test(entry.name))
    .map((entry): [string, string] => [entry.name, readFileSync(join(folder, entry.name), "utf8")])
    .sort(([a], [b]) => (a < b ? -1 : 1));
}

export function rustLicences(program: string, metadata: Metadata): string {
  return packagesOf(program, metadata)
    .map((each) => {
      const texts = textsIn(dirname(each.manifest_path));
      if (texts.length === 0) throw new Error(`the package ${each.name} ${each.version} has no licence file`);
      return texts.map(([file, text]) => section(`${each.name} ${each.version} (${each.license ?? "no expression"}): ${file}`, text)).join("");
    })
    .join("");
}

/** The library of Rust itself, from the toolchain that built the program. */
export function toolchainLicences(sysroot: string): string {
  const folder = join(sysroot, "share", "doc", "rust", "licenses");
  const texts = ["MIT.txt", "Apache-2.0.txt"].map((name) => join(folder, name));
  const missing = texts.find((path) => !existsSync(path));
  if (missing !== undefined) throw new Error(`the toolchain has no ${missing}`);
  return texts.map((path) => section(`The Rust standard library: ${path.slice(folder.length + 1)}`, readFileSync(path, "utf8"))).join("");
}
