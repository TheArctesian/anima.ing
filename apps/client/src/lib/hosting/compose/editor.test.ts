import { expect, it } from 'vitest';
import type { ComposeFromRun } from './api';
import { checkSummary, conversionDetails, conversionSummary, environmentProblems, lineCount, offsetOf } from './editor';

it('finds the environment lines that Compose does not read as a variable, with no value', () => {
  const text = '# comment\n\nTOKEN=a\nexport PORT=1\nnot a line\n1BAD=x\n';
  expect(environmentProblems(text)).toEqual([
    { line: 5, reason: 'no_equals' },
    { line: 6, reason: 'bad_name' },
  ]);
  expect(JSON.stringify(environmentProblems('SECRET'))).not.toContain('SECRET');
});

it('counts lines and places the cursor at a line and column', () => {
  expect(lineCount('')).toBe(0);
  expect(lineCount('a\nb\n')).toBe(2);
  const text = 'services:\n  web:\n    image: x';
  expect(text.slice(offsetOf(text, 3, 5))).toBe('image: x');
  expect(offsetOf(text, 9, 1)).toBe(text.length);
});

it('summarises a check and a conversion', () => {
  const warning = { code: 'VERSION_OBSOLETE', severity: 'WARNING', line: 1, column: 1, serviceNumber: null, key: null } as const;
  expect(checkSummary({ syntaxValid: true, problems: [warning], cut: false })).toBe('Syntax passed with 1 warning.');
  expect(checkSummary({ syntaxValid: false, problems: [{ ...warning, severity: 'ERROR' }], cut: true })).toContain('more problems');
  const refused: ComposeFromRun = { composeFile: null, refusal: 'PIPE', refusedAt: 12, notes: [], notConverted: [] };
  expect(conversionSummary(refused)).toBe('Not converted at character 12: Pipe.');
  expect(conversionDetails({ ...refused, notes: ['REMOVE_NOT_KEPT'], notConverted: ['--init'] })).toEqual(['Remove not kept', 'Not in the file: --init']);
});
