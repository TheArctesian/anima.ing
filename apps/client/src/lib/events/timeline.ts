import type { LogEvent } from './api';

export interface Interval { start: number; end: number }

export function inRange(rows: readonly LogEvent[], range: Interval | null) {
  if (!range) return rows;
  return rows.filter(row => {
    const at = Date.parse(row.at);
    return at >= range.start && at < range.end;
  });
}

export function histogram(rows: readonly LogEvent[], count = 60) {
  const times = rows.map(row => Date.parse(row.at)).filter(Number.isFinite);
  if (!times.length) return [];
  const start = Math.min(...times);
  const width = Math.max(1, Math.ceil((Math.max(...times) - start + 1) / count));
  const bins = Array.from({length: count}, (_, i) => ({
    start: start + i * width, end: start + (i + 1) * width, ERROR: 0, WARNING: 0, INFO: 0, total: 0,
  }));
  for (const row of rows) {
    const bin = bins[Math.floor((Date.parse(row.at) - start) / width)];
    if (bin) { bin[row.severity]++; bin.total++; }
  }
  return bins;
}

function quote(text: string) {
  const safe = /^[\s]*[=+@-]|^[\t\r\n]/u.test(text) ? "'" + text : text;
  return '"' + safe.replaceAll('"','""') + '"';
}

export function eventCsv(rows: readonly LogEvent[], header = true) {
  return [...(header ? ['Time (UTC),Severity,Source,Device,Message,ID'] : []), ...rows.map(row =>
    [row.at,row.severity,row.source,row.deviceName ?? '',row.message,row.id].map(quote).join(','))].join('\r\n');
}
