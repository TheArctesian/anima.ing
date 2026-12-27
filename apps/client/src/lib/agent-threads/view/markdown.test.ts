import { describe, expect, it } from 'vitest';
import { inlineParts, markdownBlocks } from './markdown';

describe('the Markdown of a reply', () => {
  it('THR-019: a text is paragraphs, headings, lists and code blocks, in order', () => {
    const blocks = markdownBlocks('# Plan\n\nFirst line\nsecond line\n\n- one\n- two\n\n1. first\n2. second\n\n```ts\nconst a = 1;\n\nconst b = 2;\n```\nDone.');
    expect(blocks.map((block) => block.kind)).toEqual(['heading', 'paragraph', 'list', 'list', 'code', 'paragraph']);
    expect(blocks[1]).toEqual({ kind: 'paragraph', inline: [{ kind: 'text', text: 'First line\nsecond line' }] });
    expect(blocks[2]).toMatchObject({ ordered: false, items: [[{ kind: 'text', text: 'one' }], [{ kind: 'text', text: 'two' }]] });
    expect(blocks[3]).toMatchObject({ ordered: true });
    expect(blocks[4]).toEqual({ kind: 'code', language: 'ts', text: 'const a = 1;\n\nconst b = 2;' });
  });

  it('THR-019: code in a line and bold are parts; a tag stays text', () => {
    expect(inlineParts('Run `bun test` and **wait** <b>here</b>')).toEqual([
      { kind: 'text', text: 'Run ' },
      { kind: 'code', text: 'bun test' },
      { kind: 'text', text: ' and ' },
      { kind: 'bold', text: 'wait' },
      { kind: 'text', text: ' <b>here</b>' },
    ]);
  });

  it('THR-019: a code block with no end takes the rest, and a heading mark inside code is code', () => {
    expect(markdownBlocks('```\n# not a heading\n- not a list')).toEqual([{ kind: 'code', language: '', text: '# not a heading\n- not a list', unterminated: true }]);
  });

  it('THR-019: a longer fence holds a shorter one, and an empty text has no block', () => {
    expect(markdownBlocks('````md\n```\ninner\n```\n````')).toEqual([{ kind: 'code', language: 'md', text: '```\ninner\n```' }]);
    expect(markdownBlocks('  \n')).toEqual([]);
  });
});

it('keeps over-budget table rows literal without recognizing a second table within them', () => {
  const head = Array.from({ length: 512 }, () => 'cell').join(' | ');
  const divider = Array.from({ length: 512 }, () => '---').join(' | ');
  const shortRows = Array.from({ length: 12 }, (_, index) => 'row ' + String(index));
  const bait = 'same table | still a row';
  const next = 'new | table';
  const blocks = markdownBlocks([head, divider, ...shortRows, bait, '--- | ---', '', next, '--- | ---'].join('\n'));

  expect(blocks.map((block) => block.kind)).toEqual(['table', 'paragraph', 'table']);
  const [prefix, remainder] = blocks;
  if (prefix?.kind !== 'table' || remainder?.kind !== 'paragraph') throw new Error('Missing table prefix or literal remainder');
  const firstCells = prefix.rows.map((row) => row[0]?.[0]?.text);
  const keptRows = remainder.inline[0]?.text.split('\n');
  expect([...firstCells, ...keptRows ?? []]).toEqual([...shortRows, bait, '--- | ---']);
});

it('keeps only the language of a fenced reply with metadata and requires a bare closing fence', () => {
  for (const marker of ['~~~', '```']) {
    const body = ['-before', '+after', marker + ' title="still source"'].join('\n');
    expect(markdownBlocks([marker + ' diff\ttitle="hello.ts" {1,2}', body, marker + '  '].join('\n')))
      .toEqual([{ kind: 'code', language: 'diff', text: body }]);
  }
});

it('keeps incomplete labelled code streaming and rejects backticks in backtick info strings', () => {
  expect(markdownBlocks('~~~ts title="file.ts"\n<b>')).toEqual([{ kind: 'code', language: 'ts', text: '<b>', unterminated: true }]);
  expect(markdownBlocks('```ts title=`file`')[0]?.kind).toBe('paragraph');
});

it('keeps ordered steps after code or blank lines and leaves bullets unnumbered', () => {
  const reply = ['1. Install', '~~~sh', 'bun install', '~~~', '2. Start', '3. Verify', '', '4) Finish', '- Done', '0. Reset'];
  const lists = markdownBlocks(reply.join('\n')).filter(block => block.kind === 'list');
  expect(lists.map(block => block.start)).toEqual([1, 2, 4, undefined, 0]);
  expect(lists.map(block => block.items.length)).toEqual([1, 2, 1, 1, 1]);
});
