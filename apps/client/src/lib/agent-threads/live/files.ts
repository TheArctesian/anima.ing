/** A path from the thread's working folder (TH108). */
export interface FoundFile {
  readonly path: string;
  readonly folder: boolean;
}

export function filesFrom(value: unknown): FoundFile[] | null {
  if (!Array.isArray(value)) return null;
  const paths: FoundFile[] = [];
  for (const found of value as unknown[]) {
    if (typeof found !== 'object' || found === null) return null;
    const { path, folder } = found as { readonly path?: unknown; readonly folder?: unknown };
    if (typeof path !== 'string' || typeof folder !== 'boolean') return null;
    paths.push({ path, folder });
  }
  return paths;
}

/** What the runner says of a folder: its notice (THR-046), the files that match (TH108), or the folders in it (TH113). */
export type FolderOutcome =
  | { readonly outcome: 'folder'; readonly notice: readonly string[] }
  /** The best match first. */
  | { readonly outcome: 'files'; readonly paths: readonly FoundFile[]; readonly more: boolean }
  /** `folder` is the real path; the names are sorted. */
  | { readonly outcome: 'folders'; readonly folder: string; readonly folders: readonly string[]; readonly more: boolean };

function names(value: unknown): readonly string[] | null {
  return Array.isArray(value) && value.every((name) => typeof name === 'string') ? (value as string[]) : null;
}

export function folderOutcomeFrom(value: Readonly<Record<string, unknown>>): FolderOutcome | null {
  if (value.outcome === 'folders') {
    const folders = names(value.folders);
    return folders === null || typeof value.folder !== 'string' ? null : { outcome: 'folders', folder: value.folder, folders, more: value.more === true };
  }
  if (value.outcome === 'files') {
    const paths = filesFrom(value.paths);
    return paths === null ? null : { outcome: 'files', paths, more: value.more === true };
  }
  if (value.outcome !== 'folder') return null;
  const notice = names(value.notice);
  return notice === null ? null : { outcome: 'folder', notice };
}

export type FilePreview =
  | { readonly result: 'text'; readonly text: string; readonly truncated: boolean }
  | { readonly result: 'unavailable' | 'not_text' };

export interface WorkspaceFileAction { readonly call: 'workspace_file'; readonly thread: string; readonly path: string }
export interface WorkspaceFileOutcome { readonly outcome: 'workspace_file'; readonly result: FilePreview }

export function workspaceFileFrom(value: unknown): WorkspaceFileOutcome | null {
  if (typeof value !== 'object' || value === null) return null;
  const { result, text, truncated } = value as { result?: unknown; text?: unknown; truncated?: unknown };
  if (result === 'unavailable' || result === 'not_text') return { outcome: 'workspace_file', result: { result } };
  return result === 'text' && typeof text === 'string' && text.length <= 65_536 && typeof truncated === 'boolean'
    ? { outcome: 'workspace_file', result: { result, text, truncated } }
    : null;
}
