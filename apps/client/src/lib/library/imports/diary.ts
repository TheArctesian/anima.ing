import { parse } from 'papaparse';
export interface Viewing {
  title: string;
  released?: number | null;
  finished?: string | null;
}
export function diary(csv: string): Viewing[] {
  const result = parse<Record<string, string>>(csv, { header: true, skipEmptyLines: 'greedy' });
  if (!result.data.length || result.errors.length) throw new Error('Choose a Letterboxd diary CSV.');
  return result.data.map((r) => {
    const title = r.Name?.trim();
    const released = Number(r.Year);
    const finished = r['Watched Date'];
    if (!title || !Number.isInteger(released) || released < 1 || released > 9999 || !/^\d{4}-\d\d-\d\d$/.test(finished))
      throw new Error('Each row needs a film name, release year and watched date.');
    return { title, released, finished };
  });
}
export function same(a: Viewing, b: Viewing) {
  return a.title.trim().toLowerCase() === b.title.trim().toLowerCase() && a.released === b.released;
}
