import '$lib/platform/no-eval';
import { createStreamingParser } from '@openuidev/lang-core';

export const FORMAT = [
  'Answer in Markdown. For structured results you may instead return only one OpenUI statement.',
  'For facts use root = Card("Title", [["Label","Value"],["Label","Value"]]).',
  'For comparisons use root = Table("Title", [["Column","Column"],["Value","Value"]]).',
  'Use JSON strings and arrays only. No actions or code.',
  '', 'User request:', '',
].join('\n');

const definition = {
  type: 'object',
  properties: { title: { type: 'string' }, rows: { type: 'array' } },
  required: ['title', 'rows'],
};
const schema = { $defs: { Card: definition, Table: definition }, properties: { Card: {}, Table: {} } };

interface Panel {
  kind: 'Card' | 'Table';
  title: string;
  rows: string[][];
}

function cells(row: unknown): row is string[] {
  return Array.isArray(row) && row.length >= 2 && row.length <= 8
    && row.every((cell: unknown) => typeof cell === 'string' && cell.length <= 1024);
}

function matrix(rows: unknown): rows is string[][] {
  return Array.isArray(rows) && rows.length > 0 && rows.length <= 50 && rows.every(cells)
    && rows.every((row) => row.length === rows[0]?.length);
}

export function panel(text: string): Panel | null {
  if (text.length > 16_384) return null;
  const fenced = /^```openui\s*\n([\s\S]*?)\n```$/u.exec(text.trim());
  const source = fenced?.[1] ?? text.trim();
  const match = /^root\s*=\s*(Card|Table)\(([\s\S]*)\)$/u.exec(source);
  if (!match) return null;
  try {
    // Bound the parser input to a single literal call. Never evaluate model expressions.
    const args: unknown = JSON.parse('[' + match[2] + ']');
    if (!Array.isArray(args) || args.length !== 2 || typeof args[0] !== 'string' || !matrix(args[1])) return null;
    return parsePanel(source);
  } catch {
    // Invalid or incomplete replies remain readable in the Markdown renderer.
    return null;
  }
}

function parsePanel(source: string): Panel | null {
  const result = createStreamingParser(schema).set(source, true);
  const root = result.root;
  if (!root || root.partial || result.meta.errors.length || result.meta.statementCount !== 1) return null;
  const { typeName: kind, props: { title, rows } } = root;
  if (typeof title !== 'string' || !title.trim() || !matrix(rows)) return null;
  if (kind === 'Card' && rows[0]?.length === 2) return { kind, title, rows };
  if (kind === 'Table' && rows.length > 1) return { kind, title, rows };
  return null;
}
