import type { CatalogueApplication } from './api';

/** HOST-065: the words of the button that opens the review of the update; null when none is offered or it is ignored. */
export function offer(application: CatalogueApplication): string | null {
  const update = application.update;
  if (update === null || application.state !== 'UPDATE') return null;
  return update.version === application.version ? `Update to ${update.version} (revision ${String(update.revision)})` : `Update to ${update.version}`;
}

/** HOST-065, HOST-066: the one short line of an application that is not simply up to date, or ''. */
export function standing(application: CatalogueApplication): string {
  if (application.state === 'LEFT_CATALOGUE') return 'No longer in the catalogue. It keeps running, with no updates.';
  if (application.state === 'SKIPPED' && application.update !== null) return `${application.update.version} ignored`;
  if (application.deprecated !== null) return `Deprecated: ${application.deprecated.note}`;
  return '';
}

export type DiffLineKind = 'file' | 'hunk' | 'added' | 'removed' | 'same';
export interface DiffLine { readonly kind: DiffLineKind; readonly text: string }

/** HOST-068: the lines of the unified diff of one recipe file; its first two lines name the installed and the offered file. */
export function diffLines(diff: string): readonly DiffLine[] {
  const lines = diff.endsWith('\n') ? diff.slice(0, -1).split('\n') : diff.split('\n');
  return lines.map((text, index): DiffLine => {
    if (index < 2) return { kind: 'file', text };
    if (text.startsWith('@@')) return { kind: 'hunk', text };
    if (text.startsWith('+')) return { kind: 'added', text };
    if (text.startsWith('-')) return { kind: 'removed', text };
    return { kind: 'same', text };
  });
}
