import { createHash, randomUUID } from 'node:crypto';
import { lstatSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { gallery, sourceLinks, type Declaration, type GalleryCase } from './gallery-list.ts';

type Source = Declaration & { fingerprint: string };

interface Runtime {
  status: 'missing' | 'invalid' | 'ready';
  eligible: Map<string, string>;
  represented: Set<string>;
  backlog: { path: string; reason: string; id: string }[];
}

function digest(value: unknown) {
  return createHash('sha256').update(JSON.stringify(value)).digest('hex');
}

// No paths from the inventory, command line or latest-scan symlink enter this lookup.
function directory(root: string, sha: string, create: boolean) {
  if (!/^[a-f0-9]{40}$/.test(sha)) throw new Error('Expected a full Git revision');
  let folder = root;
  for (const name of ['design', '.coverage', 'gallery-' + sha]) {
    folder = join(folder, name);
    const stat = lstatSync(folder, { throwIfNoEntry: false });
    if (stat && !stat.isDirectory()) throw new Error('Unsafe gallery folder');
    if (!stat && create) mkdirSync(folder);
  }
  return folder;
}

/** Publish only after enumeration succeeds. Never expose a partially written listing. */
export function publishGallery(root: string, sha: string, cases: GalleryCase[], catalogue: readonly Declaration[]) {
  const folder = directory(root, sha, true);
  const ids = new Set(cases.map(item => item.declarationId));
  const missing = catalogue.filter(row => row.kind === 'gallery' && !ids.has(row.id)).map(row => row.id);
  const unbound = cases.filter(item => !item.declarationId || !item.screenId).map(item => item.id);
  const skipped = cases.filter(item => item.expectedStatus === 'skipped').map(item => item.id);
  const result = { sha, mode: 'list', cases, missing, unbound, skipped, digest: digest([sha, cases]) };
  const temp = join(folder, randomUUID() + '.tmp');
  writeFileSync(temp, JSON.stringify(result, null, 2) + '\n', { flag: 'wx' });
  renameSync(temp, join(folder, 'cases.json'));
  return { sha, cases: cases.length, missing: missing.length, unbound: unbound.length, skipped: skipped.length, folder };
}

function validate(item: GalleryCase, ids: Set<string>) {
  const { id, path, line, titles, project, expectedStatus } = item;
  if (typeof id !== 'string' || !id.trim() || ids.has(id)) throw new Error('Duplicate or invalid case');
  ids.add(id);
  if (!path.startsWith(gallery) || !/^[\w./-]+\.gallery\.ts$/.test(path) || path.includes('..')
      || !Number.isSafeInteger(line) || line < 1) throw new Error('Invalid source location');
  if (!Array.isArray(titles) || titles.length < 2 || !titles.every(title => typeof title === 'string' && title.trim())) {
    throw new Error('Invalid titles');
  }
  if (project !== 'webkit' || !['passed', 'failed', 'skipped'].includes(expectedStatus)) throw new Error('Invalid project or status');
}

function readCases(root: string, sha: string): GalleryCase[] | undefined {
  const file = join(directory(root, sha, false), 'cases.json');
  const stat = lstatSync(file, { throwIfNoEntry: false });
  if (!stat) return;
  if (!stat.isFile() || stat.nlink !== 1 || stat.size > 32 * 1024 * 1024) throw new Error('Unsafe gallery listing');
  const data = JSON.parse(readFileSync(file, 'utf8')) as { sha: string; mode: string; cases: GalleryCase[]; digest: string };
  if (data.sha !== sha || data.mode !== 'list' || !Array.isArray(data.cases) || !data.cases.length
      || data.digest !== digest([sha, data.cases])) throw new Error('Mismatched gallery listing');
  const ids = new Set<string>();
  for (const item of data.cases) validate(item, ids);
  return data.cases;
}

function verified(sources: Map<string, Source>, id: string | null, claimed: string | null) {
  if (!id || id !== claimed) return;
  const row = sources.get(id);
  return row?.fingerprint ? row : undefined;
}

function reconcile(cases: GalleryCase[], catalogue: readonly Source[], runtime: Runtime) {
  const sources = new Map(catalogue.map(row => [row.id, row]));
  for (const item of cases) {
    const { path, id, expectedStatus } = item;
    const links = sourceLinks(item, catalogue);
    const declaration = verified(sources, links.declarationId, item.declarationId);
    const screen = verified(sources, links.screenId, item.screenId);
    if (declaration) runtime.represented.add(declaration.id);
    else runtime.backlog.push({ path, id, reason: 'unknown gallery declaration' });
    if (declaration && screen) runtime.represented.add(screen.id);
    if (!screen) runtime.backlog.push({ path, id, reason: 'unmapped gallery screen' });
    if (expectedStatus !== 'passed') runtime.backlog.push({ path, id, reason: 'gated gallery case (' + expectedStatus + ')' });
    if (declaration && screen && expectedStatus === 'passed') {
      runtime.eligible.set('playwright:webkit:' + id, digest([item, declaration.fingerprint, screen.fingerprint]));
    }
  }
}

/** Keys can bind reviewed scenarios. Listing does not prove that any case ran or passed. */
export function loadGallery(root: string, sha: string, catalogue: readonly Source[]): Runtime {
  const runtime: Runtime = { status: 'missing', eligible: new Map(), represented: new Set(), backlog: [] };
  try {
    const cases = readCases(root, sha);
    if (cases) {
      reconcile(cases, catalogue, runtime);
      runtime.status = 'ready';
    }
  } catch {
    runtime.status = 'invalid';
    runtime.eligible.clear();
    runtime.represented.clear();
    runtime.backlog.length = 0;
  }
  if (runtime.status !== 'ready') runtime.backlog.push({ path: gallery, id: sha, reason: runtime.status + ' gallery inventory' });
  for (const row of catalogue) {
    if (!row.path.startsWith(gallery) || runtime.represented.has(row.id)) continue;
    runtime.backlog.push({ path: row.path, id: row.id, reason: 'unrepresented gallery ' + row.kind });
  }
  return runtime;
}
