import { sizeBytes, type VolumeRow } from './volumes';

export function series(row: VolumeRow): string {
  if (row.image) return row.unused ? 'status-maintenance' : 'accent';
  return row.unused ? 'status-warning' : 'accent-pressed';
}

export function areas(rows: readonly VolumeRow[]) {
  const seen = new Set<string>();
  const sizes = rows.flatMap((row) => {
    const size = row.image ? row.image.uniqueSize : row.size;
    const bytes = sizeBytes(size);
    if (bytes === null || bytes <= 0) return [];
    if (row.image) {
      if (!row.image.id || seen.has(row.image.id)) return [];
      seen.add(row.image.id);
    }
    return [{ row, size, bytes }];
  });
  sizes.sort((a, b) => b.bytes - a.bytes);
  const shown = sizes.slice(0, 4);
  const total = shown.reduce((sum, node) => sum + node.bytes, 0);
  const first = Math.min(0.7, Math.max(0.38, (shown[0]?.bytes ?? 0) / total || 0));
  return { shown, first, more: sizes.length > shown.length };
}
