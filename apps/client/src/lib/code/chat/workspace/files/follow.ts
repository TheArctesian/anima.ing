import type { RunRow } from '$lib/agent-threads/live/run';
import type { LiveEntry } from '$lib/agent-threads/live/timeline';

const FILE_TOOLS = ['Read', 'Edit', 'MultiEdit', 'Write'];
const INVALID = /[\\\p{Cc}]/u;

function ordinaryPath(path: string): boolean {
  return !INVALID.test(path) && path.split('/').every((part) => part !== '' && part !== '.' && part !== '..');
}

export function followRoot(row: RunRow | undefined): string | undefined {
  if ((row?.program !== 'claude_code' && row?.program !== 'codex') || row.previewFiles !== true || row.localTerminalCapable !== true || row.lineage != null ||
    row.workspace?.kind !== 'worktree' || row.workspace.top !== row.folder) return undefined;
  return row.folder.startsWith('/') && ordinaryPath(row.folder.slice(1)) ? row.folder : undefined;
}

/** Claude Code reports the absolute path. Relative inputs and text shown in the timeline have no confirmed root. */
function filePath(input: string, root: string): string | undefined {
  let object: unknown;
  try { object = JSON.parse(input); } catch { return undefined; }
  if (typeof object !== 'object' || object === null || !('file_path' in object) || typeof object.file_path !== 'string') return undefined;
  return relativeFile(object.file_path, root);
}

function relativeFile(path: string, root: string): string | undefined {
  if (!path.startsWith(root + '/')) return undefined;
  const relative = path.slice(root.length + 1);
  return ordinaryPath(relative) ? relative : undefined;
}

export function latestFile(entries: readonly LiveEntry[], root: string, after: number, program: RunRow['program']): { seq: number; path: string } | undefined {
  let latest: { seq: number; path: string } | undefined;
  for (const entry of entries) {
    if (entry.kind !== 'tool' || entry.completedSeq === undefined || entry.completedSeq <= (latest?.seq ?? after)) continue;
    if (entry.tool.failed) continue;
    const path = program === 'codex'
      ? (entry.tool.name === 'patch' ? entry.changedPaths?.map((path) => relativeFile(path, root)).find((path) => path !== undefined) : undefined)
      : (FILE_TOOLS.includes(entry.tool.name) ? filePath(entry.tool.input, root) : undefined);
    if (path !== undefined) latest = { seq: entry.completedSeq, path };
  }
  return latest;
}
