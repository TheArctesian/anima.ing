// Optional local API adapter. audible-cli owns login, token renewal and marketplace selection.
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, statSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import type { Entry } from './pages.ts';

function entry(value: unknown): Entry {
  if (!value || typeof value !== 'object') throw new Error('Invalid book');
  const { asin, title, authors, is_finished, percent_complete } = value as Record<string, unknown>;
  if (typeof asin !== 'string' || !/^[A-Z0-9]{10}$/.test(asin) || typeof title !== 'string' || !title.trim())
    throw new Error('Missing Audible identity');
  const progress = Number(percent_complete);
  // The upstream "rating" is a catalogue average, never a personal rating.
  return {
    external_id: asin,
    title: title.trim(),
    author: typeof authors === 'string' ? authors.trim() : '',
    status: is_finished === true ? 'finished' : progress > 0 && progress <= 100 ? 'reading' : undefined,
  };
}

export function audibleLibrary(profile: string) {
  if (!/^[a-zA-Z0-9_][a-zA-Z0-9_.-]{0,99}$/.test(profile)) throw new Error('Invalid Audible profile');
  const folder = mkdtempSync(join(tmpdir(), 'anima-audible-'));
  try {
    const path = join(folder, 'library.json');
    execFileSync('audible', ['-P', profile, 'library', 'export', '--format', 'json', '--output', path], {
      stdio: 'ignore',
      timeout: 180_000,
    });
    if (statSync(path).size > 64 * 1024 * 1024) throw new Error('Library too large');
    const records: unknown = JSON.parse(readFileSync(path, 'utf8'));
    if (!Array.isArray(records) || !records.length || records.length > 2500) throw new Error('Unexpected library size');
    const rows = records.map(entry);
    if (new Set(rows.map((row) => row.external_id)).size !== rows.length) throw new Error('Repeated Audible title');
    return rows;
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}
