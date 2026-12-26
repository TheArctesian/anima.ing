import { createHash } from 'node:crypto';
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

function decode(ids: string[], bytes: Buffer): Buffer[] | undefined {
  let cursor = 0;
  const contents: Buffer[] = [];
  for (const id of ids) {
    const end = bytes.indexOf(10, cursor);
    if (end < 0) return;
    const header = bytes.toString('utf8', cursor, end);
    const match = /^([a-f0-9]+) blob (\d+)$/.exec(header);
    if (!match || match[1] !== id) throw new Error('Unexpected Git source header for ' + id);
    const size = Number(match[2]);
    const boundary = end + 1 + size;
    if (!Number.isSafeInteger(boundary) || boundary >= bytes.length) return;
    if (bytes[boundary] !== 10) throw new Error('Invalid Git source delimiter for ' + id);
    contents.push(bytes.subarray(end + 1, boundary));
    cursor = boundary + 1;
  }
  if (cursor !== bytes.length) throw new Error('Trailing Git source bytes');
  return contents;
}

/** Discard a truncated response in full and request smaller groups once. Never accept a partial snapshot. */
function blobBatch(ids: string[], read: (keys: string[]) => Buffer): Buffer[] {
  const result = decode(ids, read(ids));
  if (result) return result;
  const contents: Buffer[] = [];
  for (let i = 0; i < ids.length; i += 32) {
    const keys = ids.slice(i, i + 32);
    if (keys.length === ids.length) throw new Error('Incomplete Git source batch at ' + keys[0]);
    const chunk = decode(keys, read(keys));
    if (!chunk) throw new Error('Incomplete Git source batch at ' + keys[0]);
    contents.push(...chunk);
  }
  return contents;
}

export function sourceBatch(ids: string[], read: (keys: string[]) => Buffer): string[] {
  return blobBatch(ids, read).map(bytes => bytes.toString('utf8'));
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
    const texts = sourceBatch(batch, keys => execFileSync('git', ['cat-file', '--batch'], {
      cwd: root, input: keys.join('\n') + '\n', maxBuffer: 64 * 1024 * 1024,
    }));
    batch.forEach((id, index) => contents.set(id, texts[index]));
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

/** Bound both the request and response. Never classify an object from an unterminated size. */
export function manifestIds(ids: string[], read: (keys: string[]) => string): string[] {
  const selected: string[] = [];
  for (let start = 0; start < ids.length; start += 128) {
    const keys = ids.slice(start, start + 128);
    const lines = read(keys).split('\n');
    const complete = lines.pop() === '';
    if (lines.length > keys.length) throw new Error('Extra Git object sizes');
    if (!complete || lines.length !== keys.length) {
      if (keys.length <= 1) throw new Error('Incomplete Git object sizes');
      const middle = Math.ceil(keys.length / 2);
      selected.push(...manifestIds(keys.slice(0, middle), read), ...manifestIds(keys.slice(middle), read));
      continue;
    }
    keys.forEach((id, index) => {
      const match = /^([a-f0-9]+) blob (\d+)$/.exec(lines[index]);
      if (!match || match[1] !== id) throw new Error('Unexpected Git object size for ' + id);
      if (Number(match[2]) <= 64 * 1024) selected.push(id);
    });
  }
  return selected;
}

const historyFolder = 'design/coverage/history/';

function reviewHistory(root: string, blobs: Map<string, string>, keys: unknown): unknown[] {
  const files = [...blobs.keys()].filter(path => path.startsWith(historyFolder));
  if (!Array.isArray(keys) || keys.length !== files.length || new Set(keys).size !== keys.length) {
    throw new Error('Incomplete or duplicate review history');
  }
  return keys.flatMap((key: unknown) => {
    if (typeof key !== 'string' || !/^[a-f0-9]{64}$/.test(key)) throw new Error('Invalid review history digest');
    const id = blobs.get(historyFolder + key + '.json');
    if (!id) throw new Error('Missing review history ' + key);
    const data = execFileSync('git', ['cat-file', 'blob', id], { cwd: root, maxBuffer: 32 * 1024 * 1024 });
    if (createHash('sha256').update(data).digest('hex') !== key) throw new Error('Corrupt review history ' + key);
    const rows: unknown = JSON.parse(data.toString('utf8'));
    if (!Array.isArray(rows) || !rows.length) throw new Error('Invalid review history entries');
    return rows as unknown[];
  });
}

/** Read only committed ledger files, including artifacts, from the local review branch. */
export function ledger(root: string) {
  const sha = git(root, 'rev-parse', '--verify', 'HEAD^{commit}');
  const paths = ['design/src', 'design/bin', 'design/coverage', 'design/package.json'];
  if (git(root, 'status', '--porcelain', '--untracked-files=all', '--', ...paths)) {
    throw new Error('Commit scanner and ledger changes before publishing a snapshot.');
  }
  const blobs = tracked(root, sha);
  function readFile(path: string) {
    const id = blobs.get('design/coverage/' + path);
    if (!id) throw new Error('Missing committed ledger file ' + path);
    return JSON.parse(git(root, 'cat-file', 'blob', id)) as unknown;
  }
  function read(path: string) {
    const data = readFile(path);
    if (path !== 'reviews.json') return data;
    if (!Array.isArray(data)) throw new Error('Expected active review records');
    const keys = blobs.has('design/coverage/review-history.json') ? readFile('review-history.json') : [];
    return [...reviewHistory(root, blobs, keys), ...data];
  }
  const cache = new Map<string, Uint8Array>();
  function artifacts(hash: string) {
    if (!/^[\da-f]{64}$/.test(hash)) return;
    const id = blobs.get('design/coverage/artifacts/' + hash);
    if (!id) return;
    if (!cache.has(hash)) cache.set(hash, execFileSync('git', ['cat-file', 'blob', id], { cwd: root, maxBuffer: 32 * 1024 * 1024 }));
    return cache.get(hash);
  }
  function preload(hashes: string[]) {
    const pending = new Map<string, string>();
    for (const hash of hashes) {
      if (cache.has(hash) || !/^[a-f0-9]{64}$/.test(hash)) continue;
      const id = blobs.get('design/coverage/artifacts/' + hash);
      if (id) pending.set(id, hash);
    }
    // Batch small manifests only. Images and large reports stay on demand.
    const keys = manifestIds([...pending.keys()], ids => execFileSync('git', ['cat-file', '--batch-check'], {
      cwd: root, input: ids.join('\n') + '\n', encoding: 'utf8',
    }));
    for (let start = 0; start < keys.length; start += 256) {
      const batch = keys.slice(start, start + 256);
      const bytes = blobBatch(batch, ids => execFileSync('git', ['cat-file', '--batch'], {
        cwd: root, input: ids.join('\n') + '\n', maxBuffer: 32 * 1024 * 1024,
      }));
      batch.forEach((id, index) => {
        const hash = pending.get(id);
        if (!hash) throw new Error('Unexpected artifact ' + id);
        cache.set(hash, bytes[index]);
      });
    }
  }
  return { sha, read, artifacts, preload };
}
