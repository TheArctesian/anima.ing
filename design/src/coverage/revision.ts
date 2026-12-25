import { execFileSync } from 'node:child_process';
import { Database } from 'bun:sqlite';
import { join } from 'node:path';

function git(root: string, ...args: string[]): string {
  return execFileSync('git', args, { cwd: root, encoding: 'utf8', maxBuffer: 32 * 1024 * 1024 }).trimEnd();
}

export interface Snapshot {
  read: (path: string) => string;
  sha: string;
  blobs: Map<string, string>;
}

/** Only committed regular files. Never follow a symlink or read environment files. */
export function tracked(root: string, sha: string): Map<string, string> {
  const files = new Map<string, string>();
  for (const entry of git(root, 'ls-tree', '-rz', sha).split('\0')) {
    const match = /^100(?:644|755) blob ([a-f0-9]+)\t(.+)$/s.exec(entry);
    if (match && !/(^|\/)\.env(\.|$)/.test(match[2])) files.set(match[2], match[1]);
  }
  return files;
}

/** Read approved source extensions directly from Git. No checkout, hooks or code from the target revision. */
function sources(root: string, blobs: Map<string, string>) {
  const ids = new Set<string>();
  for (const [path, id] of blobs) {
    if (/^(?:docs|quality|design|\.github)\//.test(path)) continue;
    if (/\.(?:svelte|[jt]s|mjs|swift|kt|java|mm?|dart|rs|go|py|sh|ps1|css)$/i.test(path)) ids.add(id);
  }
  const contents = new Map<string, string>();
  const queue = [...ids];
  for (let start = 0; start < queue.length; start += 512) {
    const batch = queue.slice(start, start + 512);
    const bytes = execFileSync('git', ['cat-file', '--batch'], {
      cwd: root, input: batch.join('\n') + '\n', maxBuffer: 64 * 1024 * 1024,
    });
    let cursor = 0;
    for (const id of batch) {
      const end = bytes.indexOf(10, cursor);
      const [oid, type, raw] = bytes.toString('ascii', cursor, end).split(' ');
      const size = Number(raw);
      if (id !== oid || type !== 'blob' || !Number.isSafeInteger(size) || end + size >= bytes.length) {
        throw new Error('Incomplete Git source batch');
      }
      contents.set(id, bytes.toString('utf8', end + 1, end + 1 + size));
      cursor = end + size + 2;
    }
  }
  return (path: string) => {
    const text = contents.get(blobs.get(path) ?? '');
    if (text === undefined) throw new Error('Unindexed source ' + path);
    return text;
  };
}

export function atRevision<T>(root: string, ref: string, inspect: (snapshot: Snapshot) => T): T {
  const sha = git(root, 'rev-parse', '--verify', '--end-of-options', ref + '^{commit}');
  const blobs = tracked(root, sha);
  return inspect({ sha, blobs, read: sources(root, blobs) });
}

/** A single SQLite writer across linked worktrees. Process death releases the OS lock. */
export function exclusive<T>(root: string, run: () => T): T {
  const path = join(git(root, 'rev-parse', '--path-format=absolute', '--git-common-dir'), 'anima-design.sqlite');
  const db = new Database(path, { create: true });
  try {
    db.run('PRAGMA busy_timeout=0');
    db.run('BEGIN IMMEDIATE');
    return run();
  } finally {
    db.close();
  }
}
