import { execFileSync } from 'node:child_process';
import { lstatSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { sourceKind } from './source-kind.ts';

/** A candidate file can own several states. Its presence alone proves no scenario. */
export interface Surface {
  readonly path: string;
  readonly kind: string;
}

function worktree(root: string): string[] {
  const names = execFileSync('git', ['ls-files', '--cached', '--others', '--exclude-standard', '-z'], {
    cwd: root, encoding: 'utf8', maxBuffer: 32 * 1024 * 1024,
  });
  return names.split('\0').filter((path) => path && eligible(path) &&
    lstatSync(join(root, path), { throwIfNoEntry: false })?.isFile());
}

function eligible(path: string): boolean {
  if (/^(?:docs|quality|design|\.github|apps\/client\/browser)\//.test(path)) return false;
  if (/(?:^|\/)(?:node_modules|\.git|\.svelte-kit|\.env[^/]*|\.\.?)(?:\/|$)/.test(path)) return false;
  return /\.(?:svelte|vue|astro|[jt]sx?|mjs|html?|hbs|njk|twig|tmpl|qml|storyboard|xib|xml|xaml|slint|ui|dart|swift|kt|java|mm?|rs|go|py|sh|ps1|json)$/i.test(path);
}

/**
 * Scan source files, regardless of active feature flags or host platform. A snapshot
 * caller supplies its own path list and reader, so a new checkout is unnecessary.
 * Keep git's slash-separated paths, including brackets and route groups, as identities.
 */
export function discover(
  root: string,
  paths: readonly string[] = worktree(root),
  read: (path: string) => string = (path) => readFileSync(join(root, path), 'utf8'),
): Surface[] {
  const surfaces: Surface[] = [];
  for (const path of [...new Set(paths)].sort()) {
    if (/^(?:\/|[A-Za-z]:)|\\/.test(path)) throw new Error('Expected a repository-relative Git path.');
    if (!eligible(path)) continue;
    const kind = sourceKind(path, read);
    if (kind) surfaces.push({ path, kind });
  }
  return surfaces;
}
