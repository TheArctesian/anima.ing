import { mkdirSync, mkdtempSync, renameSync, symlinkSync, writeFileSync } from 'node:fs';
import { basename, join, resolve } from 'node:path';
import { atRevision, exclusive, ledger } from '../src/coverage/revision.ts';
import { collect, compare } from '../src/coverage/snapshot.ts';
import { dashboard } from '../src/coverage/dashboard.ts';
import type { Review } from '../src/coverage/register.ts';

const root = resolve(import.meta.dir, '../..');
const output = join(root, 'design/.coverage');
const latest = join(output, 'current');
const option = (key: string) => process.argv.find(word => word.startsWith(key + '='))?.slice(key.length + 1);
const ref = option('--ref') ?? 'origin/dev';
exclusive(root, () => {
  const proof = ledger(root);
  const records = proof.read('reviews.json') as Review[];
  const base = option('--base') ?? (proof.read('checkpoint.json') as { base: string }).base;
  const scan = (rev: string) => atRevision(root, rev, tree => {
    const active = records.filter(row => row.commit === tree.sha || row.revalidated?.sha === tree.sha);
    proof.preload(active.flatMap(row => row.cases.flatMap(item => item.regression ? [item.regression.evidence] : [])));
    return collect(tree, root, records, proof.artifacts);
  });
  const current = scan(ref);
  const { sha, surfaces, scenarios, graph, runtime, backlog: pending } = current;
  const previous = base === sha || base === ref ? current : scan(base);
  if (!surfaces.length || !scenarios.length) throw new Error('Empty discovery result. Check source paths before publishing.');
  const inventory = {
    sha, ledger: proof.sha, surfaces, scenarios, gallery: runtime.gallery, browser: runtime.browser,
    bindings: Object.fromEntries(runtime.eligible),
  };
  const drift = compare(previous, inventory);
  const removals = [
    ...drift.surfaces.removed.map(path => ({ measure: 'removed surface', path })),
    ...drift.scenarios.removed.map(path => ({ measure: 'removed scenario', path })),
  ];
  const outstanding = runtime.backlog.map(({ path, reason, id }) => ({ path, measure: reason, id }));
  const backlog = [...pending, ...removals, ...outstanding];
  const dynamic = scenarios.filter(item => (item.dynamic || item.kind === 'unresolved') && !runtime.represented.has(item.id)).length;
  mkdirSync(output, { recursive: true });
  const folder = mkdtempSync(join(output, sha + '-'));
  for (const [name, value] of Object.entries({ inventory, drift, graph, backlog })) {
    writeFileSync(join(folder, name + '.json'), JSON.stringify(value, null, 2) + '\n');
  }
  writeFileSync(join(folder, 'index.html'), dashboard(surfaces, sha, scenarios.length, dynamic));
  const link = folder + '.link';
  symlinkSync(basename(folder), link, 'dir');
  renameSync(link, latest);
  console.log({ sha, surfaces: surfaces.length, declarations: scenarios.length, dynamic, gallery: runtime.gallery, browser: runtime.browser, pending: backlog.length, latest });
  if (process.argv.includes('--strict') && (backlog.length || dynamic)) process.exitCode = 1;
});
