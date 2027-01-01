import { createHash } from 'node:crypto';
import { dirname, posix } from 'node:path';
import ts from 'typescript';
import { componentTests } from './component/vitest.ts';
import type { Snapshot } from './revision.ts';

const client = 'apps/client/src/';
const browser = 'apps/client/browser/';
const routes = client + 'routes/';
const suffixes = ['', '.ts', '.js', '.svelte', '/index.ts', '/index.js'];
const imports = /(?:\bfrom\s*|\bimport\s*\(?\s*|@import\s*)["']([^"']+)["']/g;

function local(path: string, target: string, files: ReadonlyMap<string,string>): string | undefined {
  const base = target.startsWith('$lib/') ? client + 'lib' : dirname(path);
  if (!target.startsWith('.') && !target.startsWith('$lib/')) return;
  const name = posix.join(base, target.replace(/^\$lib\//, '').split('?')[0]);
  return suffixes.map(ext => name + ext).find(candidate => files.has(candidate));
}

export function dependencies(path: string, source: string, files: ReadonlyMap<string,string>): string[] {
  const links = new Set<string>();
  for (const match of source.matchAll(imports)) {
    const resolved = local(path, match[1], files);
    if (resolved) links.add(resolved);
  }
  return [...links].sort();
}

export function closure(path: string, graph: ReadonlyMap<string,string[]>): Set<string> {
  const visited = new Set([path]);
  for (const current of visited) {
    for (const next of graph.get(current) ?? []) visited.add(next);
  }
  return visited;
}

function digest(paths: Iterable<string>, files: ReadonlyMap<string,string>): string {
  const hash = createHash('sha256');
  for (const path of [...paths].sort()) hash.update(JSON.stringify([path, files.get(path)]));
  return hash.digest('hex');
}

// SvelteKit wires these without imports. Keep ancestor layouts for reset routes as
// a conservative superset. A page also depends on its own universal/server loads.
function routeLinks(paths: string[]) {
  const byDirectory = new Map<string, string[]>();
  for (const path of paths) {
    if (!path.startsWith(routes) || !/\/\+(?:layout|page)(?:@[^/]*)?(?:\.server)?\.(?:svelte|[jt]s)$/.test(path)) continue;
    const dir = dirname(path);
    byDirectory.set(dir, [...byDirectory.get(dir) ?? [], path]);
  }
  return (path: string) => {
    const result: string[] = [];
    if (!path.startsWith(routes) || !/\/\+(?:page|layout|error)\b/.test(path)) return result;
    for (let dir = dirname(path); dir + '/' === routes || dir.startsWith(routes); dir = dirname(dir)) {
      for (const link of byDirectory.get(dir) ?? []) {
        const page = dir === dirname(path) && path.includes('/+page');
        if (path !== link && (page || link.includes('/+layout'))) result.push(link);
      }
    }
    return result;
  };
}

// A second Vite window mounts Svelte from its own main module outside SvelteKit.
// Include the boot imports even though the component never imports its host.
function windowLinks(path: string, blobs: ReadonlyMap<string, string>): string[] {
  const name = /^apps\/client\/src\/([^/]+)\/.*\.svelte$/.exec(path)?.[1];
  if (!name) return [];
  const folder = client + name + '/';
  const html = folder + 'index.html';
  if (!blobs.has(html)) return [];
  return [html, folder + 'main.ts', folder + 'main.js', folder + 'main.mjs', 'apps/client/vite.' + name + '.config.ts']
    .filter(entry => blobs.has(entry));
}

function moduleGraph({ read, blobs }: Snapshot, paths: string[]) {
  const graph = new Map<string,string[]>();
  const implicit = routeLinks(paths);
  for (const path of paths) {
    if (!path.startsWith(client) && !path.startsWith(browser)) continue;
    if (!/\.(ts|svelte|css|m?js)$/.test(path) || path.endsWith('.test.ts')) continue;
    const links = [...dependencies(path, read(path), blobs), ...implicit(path), ...windowLinks(path, blobs)];
    graph.set(path, [...new Set(links)].sort());
  }
  return graph;
}

function familyKeys(paths: string[], graph: Map<string,string[]>, blobs: Map<string,string>) {
  const shared = paths.filter(path => /^(design\/tokens\/|apps\/client\/(static\/|src\/(styles\/|app\.html|routes\/\+layout))|bun\.lock$)/.test(path));
  const harness = paths.filter(path => path.startsWith(browser) &&
    (/\/(synthetic|isolation)\/|\.config\.ts$/.test(path) || path === browser + 'gallery/gallery.gallery.ts'));
  function expand(roots: string[]) {
    const members = new Set(roots);
    for (const path of members) for (const link of graph.get(path) ?? []) members.add(link);
    return digest(members, blobs);
  }
  const web = expand(shared);
  const scenario = web + '.' + expand(harness);
  // Rust, Tauri, mobile descriptors and resources are wired by their build
  // systems. Bound the fallback to each product tree, excluding test projects.
  const keys = new Map<string,string>();
  return (path: string) => {
    if (path.startsWith(client)) return web;
    if (path.startsWith(browser)) return scenario;
    const root = path.split('/').slice(0, 2).join('/') + '/';
    if (!keys.has(root)) {
      const members = paths.filter(name => name.startsWith(root) && !/\/(tests|androidTest|fixtures)\//.test(name));
      if (/^(apps\/desktop|crates)\//.test(root)) members.push('Cargo.lock', 'Cargo.toml');
      keys.set(root, digest(members, blobs));
    }
    return web + '.' + keys.get(root);
  };
}

function* componentInputs(path: string, source: string, blobs: Map<string, string>) {
  if (componentTests.match(path)) {
    const folder = path.startsWith(client) ? 'apps/client' : dirname(path);
    for (const name of ['vite.config.ts', 'vitest.config.ts']) {
      const config = folder + '/' + name;
      if (blobs.has(config)) yield config;
    }
  }
  // Isolated profiles use a local path helper for Vite alias replacements.
  if (path.endsWith('/vite.config.ts')) {
    for (const match of source.matchAll(/\breplacement:\s*path\(['"]([^'"]+)['"]\)/g)) {
      const target = local(path, './' + match[1], blobs);
      if (target) yield target;
    }
  }
}

// Vite can resolve a source TypeScript file for a JS-spelled import. Preserve
// exact files first and use the same resolver for mock targets and setup edges.
export function componentImport(path: string, target: string, files: ReadonlyMap<string, string>) {
  const resolved = local(path, target, files);
  if (resolved) return resolved;
  const name = target.split('?')[0];
  if (!/\.[cm]?jsx?$/.test(name)) return;
  const substitute = name.replace(/\.([cm]?)js(x?)$/, '.$1ts$2');
  return local(path, substitute, files) ?? (name.endsWith('.js') ? local(path, substitute + 'x', files) : undefined);
}

// Extend only component scenario closures. Never introduce test dependencies into
// production signatures, even if a source happens to point into a fixture tree.
function componentGraph({ blobs, read }: Snapshot, production: Map<string, string[]>) {
  const graph = new Map(production);
  const pending = new Set<string>();
  for (const path of blobs.keys()) {
    if (componentTests.match(path)) pending.add(path);
  }
  for (const path of pending) {
    if (!path.startsWith('apps/client/') || !/\.([cm]?[jt]sx?|svelte|css)$/.test(path)) continue;
    const source = read(path);
    const known = production.get(path);
    const links = new Set(known ?? dependencies(path, source, blobs));
    // The TypeScript scanner handles comments between tokens, re-exports and
    // literal dynamic imports. Enrich transitive production modules only here.
    if (/\.[cm]?[jt]sx?$/.test(path)) {
      for (const { fileName } of ts.preProcessFile(source, true, true).importedFiles) {
        const target = componentImport(path, fileName, blobs);
        if (target) links.add(target);
      }
    }
    if (!known) for (const link of componentInputs(path, source, blobs)) links.add(link);
    graph.set(path, [...links].sort());
    for (const link of links) pending.add(link);
  }
  return graph;
}

export function impact(snapshot: Snapshot) {
  const paths = [...snapshot.blobs.keys()];
  const production = moduleGraph(snapshot, paths);
  const family = familyKeys(paths, production, snapshot.blobs);
  const graph = componentGraph(snapshot, production);
  return {
    graph: Object.fromEntries(graph),
    fingerprint(path: string) {
      return family(path) + '.' + digest(closure(path, componentTests.match(path) ? graph : production), snapshot.blobs);
    },
  };
}

export interface Signature { path: string; blob: string; fingerprint: string }

export function changes(previous: Signature[], current: Signature[]) {
  const old = new Map(previous.map(item => [item.path, item]));
  const next = new Set(current.map(item => item.path));
  const added: string[] = [], edited: string[] = [], impacted: string[] = [];
  for (const item of current) {
    const prior = old.get(item.path);
    if (!prior) added.push(item.path);
    else if (prior.blob !== item.blob) edited.push(item.path);
    else if (prior.fingerprint !== item.fingerprint) impacted.push(item.path);
  }
  return { added, edited, impacted, removed: previous.filter(item => !next.has(item.path)).map(item => item.path) };
}
