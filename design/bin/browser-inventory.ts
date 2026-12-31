import { execFileSync } from 'node:child_process';
import { join, resolve } from 'node:path';
import { exclusive } from '../src/coverage/revision.ts';
import { scenarios } from '../src/coverage/scenarios.ts';
import { browserCases, engines, targets } from '../src/program/browser-list.ts';
import { publishBrowser } from '../src/program/browser-runtime.ts';

const root = resolve(import.meta.dir, '../..');

function revision() {
  const git = (...args: string[]) => execFileSync('git', args, { cwd: root, encoding: 'utf8' }).trim();
  if (git('status', '--porcelain', '--untracked-files=all', '--', 'apps/client', 'design', 'bun.lock')) {
    throw new Error('Commit client and design changes before enumerating cases.');
  }
  return git('rev-parse', 'HEAD');
}

// Only on reviewed local checkouts. Static scans never invoke Playwright.
exclusive(root, () => {
  const sha = revision();
  const catalogue = scenarios(root);
  const filters = targets(catalogue);
  if (!filters.length) throw new Error('No dynamic browser declarations found');
  const cases = engines.flatMap(project => {
    const raw = execFileSync('bun', ['run', 'test:browsers', '--list', '--reporter=json', '--project=' + project, ...filters], {
      cwd: join(root, 'apps/client'), encoding: 'utf8', maxBuffer: 32 * 1024 * 1024,
    });
    return browserCases(JSON.parse(raw), catalogue, project);
  });
  if (revision() !== sha) throw new Error('Revision changed while enumerating cases.');
  console.log(publishBrowser(root, sha, cases, catalogue));
});
