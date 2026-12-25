import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { galleryCases } from '../src/coverage/gallery-list.ts';
import { exclusive } from '../src/coverage/revision.ts';
import { scenarios } from '../src/coverage/scenarios.ts';

const root = resolve(import.meta.dir, '../..');

function revision() {
  const git = (...args: string[]) => execFileSync('git', args, { cwd: root, encoding: 'utf8' }).trim();
  if (git('status', '--porcelain', '--untracked-files=all', '--', 'apps/client', 'design', 'bun.lock')) {
    throw new Error('Commit client and design changes before enumerating cases.');
  }
  return git('rev-parse', 'HEAD');
}

// Unlike the static drift scanner this executes the local, reviewed Playwright configuration.
exclusive(root, () => {
  const sha = revision();
  const catalogue = scenarios(root);
  const raw = execFileSync('bun', ['run', 'gallery', '--list', '--reporter=json'], {
    cwd: join(root, 'apps/client'), encoding: 'utf8', maxBuffer: 32 * 1024 * 1024,
  });
  const cases = galleryCases(JSON.parse(raw), catalogue);
  if (revision() !== sha) throw new Error('Revision changed while enumerating cases.');
  const ids = new Set(cases.map(item => item.declarationId));
  const missing = catalogue.filter(row => row.kind === 'gallery' && !ids.has(row.id)).map(row => row.id);
  const unbound = cases.filter(item => !item.declarationId || !item.screenId).map(item => item.id);
  const skipped = cases.filter(item => item.expectedStatus === 'skipped').map(item => item.id);
  const output = join(root, 'design/.coverage');
  mkdirSync(output, { recursive: true });
  const folder = mkdtempSync(join(output, 'gallery-' + sha + '-'));
  const result = { sha, mode: 'list', cases, missing, unbound, skipped };
  writeFileSync(join(folder, 'cases.json'), JSON.stringify(result, null, 2) + '\n');
  console.log({ sha, cases: cases.length, missing: missing.length, unbound: unbound.length, skipped: skipped.length, folder });
});
