export type Alignment = 'start' | 'center' | 'end';

const CELL_TOKEN = /\\[\\|]|\||[^\\|]+|\\/gu;
const DIVIDER = /^:?-+:?$/u;

function split(line: string): { cells: string[]; hasPipe: boolean } {
  const source = line.trim();
  const cells: string[] = [];
  let cell = '';
  let last = '';
  for (const [token] of source.matchAll(CELL_TOKEN)) {
    if (token === '|') {
      cells.push(cell.trim());
      cell = '';
    } else {
      cell += token === '\\|' ? '|' : token;
    }
    last = token;
  }
  const hasPipe = cells.length > 0;
  if (source.startsWith('|')) cells.shift();
  if (last !== '|') cells.push(cell.trim());
  return { cells, hasPipe };
}

function alignment(divider: string): Alignment {
  if (!divider.endsWith(':')) return 'start';
  return divider.startsWith(':') ? 'center' : 'end';
}

export function tableHeader(line: string, next: string): { cells: string[]; align: Alignment[] } | null {
  if (!line.includes('|')) return null;
  const { cells, hasPipe } = split(line);
  const dividers = split(next).cells;
  if (!hasPipe || cells.length === 0 || cells.length !== dividers.length || !dividers.every((each) => DIVIDER.test(each))) return null;
  return { cells, align: dividers.map(alignment) };
}

export function tableRow(line: string): string[] {
  return split(line).cells;
}
