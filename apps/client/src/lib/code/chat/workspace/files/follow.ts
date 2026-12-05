import type { RunRow } from '$lib/agent-threads/live/run';
import type { LiveEntry } from '$lib/agent-threads/live/timeline';

const FILE_TOOLS = ['Read', 'Edit', 'MultiEdit', 'Write'];
const INVALID = /[\\\p{Cc}]/u;

function ordinaryPath(path: string): boolean {
  return !INVALID.test(path) && path.split('/').every((part) => part !== '' && part !== '.' && part !== '..');
}

export function followRoot(row: RunRow | undefined): string | undefined {
  if (row?.program !== 'claude_code' || row.previewFiles !== true || row.localTerminalCapable !== true || row.lineage != null ||
    row.workspace?.kind !== 'worktree' || row.workspace.top !== row.folder) return undefined;
  return row.folder.startsWith('/') && ordinaryPath(row.folder.slice(1)) ? row.folder : undefined;
}

/** Claude Code reports the absolute path. Relative inputs and text shown in the timeline have no confirmed root. */
function filePath(input: string, root: string): string | undefined {
  let object: unknown;
  try { object = JSON.parse(input); } catch { return undefined; }
  if (typeof object !== 'object' || object === null || !('file_path' in object) || typeof object.file_path !== 'string') return undefined;
  if (!object.file_path.startsWith(root + '/')) return undefined;
  const relative = object.file_path.slice(root.length + 1);
  return ordinaryPath(relative) ? relative : undefined;
}

export function latestFile(entries: readonly LiveEntry[], root: string, after: number): { seq: number; path: string } | undefined {
  for (let index = entries.length - 1; index >= 0; index -= 1) {
    const entry = entries[index];
    if (entry?.seq === undefined) continue;
    if (entry.seq <= after) break;
    if (entry.kind !== 'tool' || !FILE_TOOLS.includes(entry.tool.name) || entry.tool.failed || entry.tool.output === null) continue;
    const path = filePath(entry.tool.input, root);
    if (path !== undefined) return { seq: entry.seq, path };
  }
  return undefined;
}
