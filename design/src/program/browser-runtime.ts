import { createHash, randomUUID } from 'node:crypto';
import { join } from 'node:path';
import { lstatSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import type { Declaration } from '../coverage/gallery-list.ts';
import type { loadGallery } from '../coverage/gallery-runtime.ts';
import { browser, dynamicBrowser, validateCases, type BrowserCase } from './browser-list.ts';

type Source = Declaration & { fingerprint: string };
type Runtime = ReturnType<typeof loadGallery>;

function digest(value: unknown) {
  return createHash('sha256').update(JSON.stringify(value)).digest('hex');
}

function directory(root: string, sha: string, create: boolean) {
  if (!/^[a-f0-9]{40}$/.test(sha)) throw new Error('Expected full Git revision');
  let folder = root;
  for (const name of ['design', '.coverage', 'browser-' + sha]) {
    folder = join(folder, name);
    const stat = lstatSync(folder, { throwIfNoEntry: false });
    if (stat && !stat.isDirectory()) throw new Error('Unsafe inventory folder');
    if (!stat && create) mkdirSync(folder);
  }
  return folder;
}

export function publishBrowser(root: string, sha: string, cases: BrowserCase[], catalogue: readonly Declaration[]) {
  validateCases(cases, catalogue);
  const folder = directory(root, sha, true);
  const temp = join(folder, randomUUID() + '.tmp');
  const listing = { sha, mode: 'list', cases, digest: digest([sha, cases]) };
  writeFileSync(temp, JSON.stringify(listing, null, 2) + '\n', { flag: 'wx' });
  renameSync(temp, join(folder, 'cases.json'));
  return { sha, folder, cases: cases.length, gated: cases.filter(gated).length };
}

function readCases(root: string, sha: string, catalogue: readonly Source[]) {
  const path = join(directory(root, sha, false), 'cases.json');
  const stat = lstatSync(path, { throwIfNoEntry: false });
  if (!stat) return;
  if (!stat.isFile() || stat.nlink !== 1 || stat.size > 32 * 1024 * 1024) throw new Error('Unsafe inventory');
  const data = JSON.parse(readFileSync(path, 'utf8')) as { sha: string; mode: string; cases: BrowserCase[]; digest: string };
  if (data.sha !== sha || data.mode !== 'list' || data.digest !== digest([sha, data.cases])) throw new Error('Stale listing');
  validateCases(data.cases, catalogue);
  return data.cases;
}

function gated(item: BrowserCase) {
  // --list cannot evaluate fixture-dependent test.skip callbacks. The layout
  // shift suite requires PerformanceObserver entries only Chromium provides.
  return item.expectedStatus !== 'passed'
    || (item.path === browser + 'acceptance/layout-shift.spec.ts' && item.project !== 'chromium');
}

/** A listed variant can be bound to evidence. It grants no review or execution credit. */
export function loadBrowser(root: string, sha: string, catalogue: readonly Source[]): Runtime {
  const result: Runtime = { status: 'missing', eligible: new Map(), represented: new Set(), backlog: [] };
  const declarations = catalogue.filter(dynamicBrowser);
  if (!declarations.length) return { ...result, status: 'ready' };
  let cases: BrowserCase[] | undefined;
  try {
    cases = readCases(root, sha, declarations);
    if (cases) result.status = 'ready';
  } catch {
    result.status = 'invalid';
  }
  if (!cases) result.backlog.push({ path: browser, id: sha, reason: result.status + ' browser inventory' });
  const fingerprints = new Map(declarations.map(row => [row.id, row.fingerprint]));
  for (const item of cases ?? []) {
    const fingerprint = fingerprints.get(item.declarationId);
    const id = 'browser:' + item.project + ':' + item.id;
    if (!fingerprint) continue;
    result.represented.add(item.declarationId);
    if (gated(item)) result.backlog.push({ path: item.path, id, reason: 'gated browser case' });
    else result.eligible.set(id, digest([item, fingerprint]));
  }
  for (const row of declarations) {
    if (!result.represented.has(row.id)) result.backlog.push({ path: row.path, id: row.id, reason: 'unrepresented dynamic browser declaration' });
  }
  return result;
}
