import { mkdirSync, mkdtempSync, readFileSync, renameSync, symlinkSync, writeFileSync } from 'node:fs';
import { basename, join, resolve } from 'node:path';
import { atRevision, exclusive } from '../src/coverage/revision.ts';
import { collect, compare, type Checkpoint } from '../src/coverage/snapshot.ts';
import { dashboard } from '../src/coverage/dashboard.ts';
import type { Review } from '../src/coverage/register.ts';

const root = resolve(import.meta.dir, '../..');
const output = join(root, 'design/.coverage');
const latest = join(output, 'current');
const option = (key: string) => process.argv.find(word => word.startsWith(key + '='))?.slice(key.length + 1);
const ref = option('--ref') ?? 'origin/dev';
const base = option('--base') ?? (json(join(root, 'design/coverage/checkpoint.json')) as { base: string }).base;

function json(file: string) {
  return JSON.parse(readFileSync(file, 'utf8')) as unknown;
}

function readPrevious(records: Review[]): Checkpoint {
  return atRevision(root, base, tree => collect(tree, records));
}

exclusive(root, () => {
  const records = json(join(root, 'design/coverage/reviews.json')) as Review[];
  const previous = readPrevious(records);
  const { sha, surfaces, scenarios, graph, backlog: pending } = atRevision(root, ref, tree => collect(tree, records));
  if (!surfaces.length || !scenarios.length) throw new Error('Empty discovery result. Check source paths before publishing.');
  const inventory = { sha, surfaces, scenarios };
  const drift = compare(previous, inventory);
  const removals = [
    ...drift.surfaces.removed.map(path => ({ measure: 'removed surface', path })),
    ...drift.scenarios.removed.map(path => ({ measure: 'removed scenario', path })),
  ];
  const backlog = [...pending, ...removals];
  const dynamic = scenarios.filter(item => item.dynamic || item.kind === 'unresolved').length;
  mkdirSync(output, { recursive: true });
  const folder = mkdtempSync(join(output, sha + '-'));
  for (const [name, value] of Object.entries({ inventory, drift, graph, backlog })) {
    writeFileSync(join(folder, name + '.json'), JSON.stringify(value, null, 2) + '\n');
  }
  writeFileSync(join(folder, 'index.html'), dashboard(surfaces, sha, scenarios.length, dynamic));
  const link = folder + '.link';
  symlinkSync(basename(folder), link, 'dir');
  renameSync(link, latest);
  console.log({ sha, surfaces: surfaces.length, declarations: scenarios.length, dynamic, pending: backlog.length, latest });
  if (process.argv.includes('--strict') && (backlog.length || dynamic)) process.exitCode = 1;
});
