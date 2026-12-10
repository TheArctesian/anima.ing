/**
 * Reads the files that the person chose for an import (THR-292): only those that `pickFiles` keeps, as text. The text
 * goes to the hub in `botImportPreview` and nowhere else; nothing keeps it or logs it (THR-280, LOG-007).
 */
import type { BotImportFile } from '$lib/hub/generated/graphql';
import { pickFiles, type ImportSourceInfo } from './sources';

export type FilesRead = { readonly ok: true; readonly files: readonly BotImportFile[] } | { readonly ok: false; readonly words: string };

/** The path of a file under the chosen folder, or its name when files were chosen one by one. */
function pathOf(file: File): string {
  return file.webkitRelativePath === '' ? file.name : file.webkitRelativePath;
}

export async function readChosen(list: FileList | readonly File[], info: ImportSourceInfo): Promise<FilesRead> {
  const files = [...list];
  const picked = pickFiles(files.map((file) => ({ path: pathOf(file), size: file.size })), info);
  if (!picked.ok) return picked;
  const keep = new Set(picked.paths);
  const chosen = files.filter((file) => keep.has(pathOf(file)));
  try {
    return { ok: true, files: await Promise.all(chosen.map(async (file) => ({ path: pathOf(file), text: await file.text() }))) };
  } catch {
    return { ok: false, words: 'A chosen file could not be read on this computer.' };
  }
}
