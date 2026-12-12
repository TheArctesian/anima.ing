import type { ComposeCheck, ComposeFromRun } from './api';

/** One line of an environment file that Compose does not read as a variable (HOST-022). It holds no value. */
export interface EnvironmentProblem {
  line: number;
  reason: 'no_equals' | 'bad_name';
}

const NAME = /^[A-Za-z_][A-Za-z0-9_.-]*$/;

/** The number of lines of a text; an empty text has none. */
export function lineCount(text: string): number {
  if (text === '') return 0;
  return text.replace(/\n$/, '').split('\n').length;
}

/**
 * The lines of an environment file that are not `NAME=value`, `export NAME=value`, a comment or empty.
 * The check runs in the browser, so no value goes to the hub before the apply.
 */
export function environmentProblems(text: string): EnvironmentProblem[] {
  const problems: EnvironmentProblem[] = [];
  text.split('\n').forEach((raw, index) => {
    const line = raw.trim();
    if (line === '' || line.startsWith('#')) return;
    const equals = line.indexOf('=');
    if (equals < 0) {
      problems.push({ line: index + 1, reason: 'no_equals' });
      return;
    }
    const name = line.slice(0, equals).replace(/^export\s+/, '').trim();
    if (!NAME.test(name)) problems.push({ line: index + 1, reason: 'bad_name' });
  });
  return problems;
}

export function environmentProblemLabel(problem: EnvironmentProblem): string {
  return problem.reason === 'no_equals' ? `Line ${problem.line} · no NAME=value` : `Line ${problem.line} · the name is not a variable name`;
}

type Problem = ComposeCheck['problems'][number];

export function problemLabel(problem: Problem): string {
  const severity = problem.severity === 'ERROR' ? 'Error' : 'Warning';
  const location = `Line ${problem.line}, column ${problem.column}`;
  const service = problem.serviceNumber === null ? '' : ` · Service ${problem.serviceNumber}`;
  const key = problem.key === null ? '' : ` · ${problem.key}`;
  return `${location} · ${severity} · ${words(problem.code)}${service}${key}`;
}

export function checkSummary(check: ComposeCheck): string {
  const warnings = check.problems.filter((problem) => problem.severity === 'WARNING').length;
  const errors = check.problems.length - warnings;
  const more = check.cut ? ' The file has more problems than are shown.' : '';
  if (!check.syntaxValid) return `Syntax failed with ${plural(errors, 'error')}.${more}`;
  if (warnings === 0) return 'Syntax passed.';
  return `Syntax passed with ${plural(warnings, 'warning')}.${more}`;
}

/** The place in the text of a line and a column, both from 1, for the cursor of the editor. */
export function offsetOf(text: string, line: number, column: number): number {
  let offset = 0;
  for (let current = 1; current < line; current += 1) {
    const end = text.indexOf('\n', offset);
    if (end < 0) return text.length;
    offset = end + 1;
  }
  const end = text.indexOf('\n', offset);
  const length = (end < 0 ? text.length : end) - offset;
  return offset + Math.min(Math.max(column - 1, 0), length);
}

export function conversionSummary(result: ComposeFromRun): string {
  if (result.refusal != null) {
    const place = result.refusedAt == null ? '' : ` at character ${result.refusedAt}`;
    return `Not converted${place}: ${words(result.refusal)}.`;
  }
  return 'Converted. Check the file, then use it.';
}

export function conversionDetails(result: ComposeFromRun): string[] {
  const notes = result.notes.map((note) => words(note));
  const options = result.notConverted.length === 0 ? [] : [`Not in the file: ${result.notConverted.join(', ')}`];
  return [...notes, ...options];
}

function words(code: string): string {
  const text = code.toLowerCase().replaceAll('_', ' ');
  return text.charAt(0).toUpperCase() + text.slice(1);
}

function plural(count: number, noun: string): string {
  return `${count} ${noun}${count === 1 ? '' : 's'}`;
}
