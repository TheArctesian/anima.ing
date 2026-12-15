import { expect, it } from 'vitest';
import type { Policy } from './declaration';
import { exitPolicy, exitSummary } from './exit';

const no: Policy = { mode: 'NO', failureLimit: null };
const always: Policy = { mode: 'ALWAYS', failureLimit: null };
const unless: Policy = { mode: 'UNLESS_STOPPED', failureLimit: null };
const onFailure = (failureLimit: string | null): Policy => ({ mode: 'ON_FAILURE', failureLimit });

it('H140 keeps the H139 policy wording and preserves the recorded retry limit', () => {
  expect(exitPolicy(null)).toBe('No declaration');
  expect(exitPolicy(no)).toBe('No restart on exit');
  expect(exitPolicy(always)).toBe('Always restart on exit');
  expect(exitPolicy(unless)).toBe('Restart unless stopped');
  expect(exitPolicy(onFailure(null))).toBe('On failure (no limit declared)');
  expect(exitPolicy(onFailure('0'))).toBe('On failure (no retry limit)');
  expect(exitPolicy(onFailure('1'))).toBe('On failure (up to 1 retry)');
  expect(exitPolicy(onFailure('18446744073709551615'))).toBe('On failure (up to 18446744073709551615 retries)');
});

it('H140 distinguishes mixed policies, explicit refusal and missing evidence', () => {
  const summary = (...policies: (Policy | null)[]) =>
    exitSummary(policies.map((restartPolicy, i) => ({ service: `api${i}`, restartPolicy })));
  for (const restart of [always, unless, onFailure(null), onFailure('1')]) {
    expect(summary(no, null, restart)).toBe('At least one service may restart on exit under its recorded policy.');
  }
  expect(summary(no, no)).toBe('All recorded service policies disable restart on exit.');
  for (const result of [summary(), summary(null), summary(no, null)]) {
    expect(result).toBe('Unknown. No recorded policy confirms a restart on exit.');
  }
});
