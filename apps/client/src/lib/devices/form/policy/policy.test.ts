import { expect, it } from 'vitest';
import { LIMIT_SENTENCE, limitProblem, updatePolicyInput } from './policy';

const stored = (sessionLimit: string) => ({ sessionLimit });

it('RA-036: 101, 2.5 and text that is no number are refused with one sentence; 1, 100, and 0 or nothing, which clear the limit, are not', () => {
  for (const text of ['101', '2.5', 'abc', '-1', '1e2']) expect(limitProblem(stored(text)), text).toBe(LIMIT_SENTENCE);
  for (const text of ['1', '100', '0', '', ' 7 ']) expect(limitProblem(stored(text)), text).toBeNull();
});

it('RA-036: an emptied or zero limit sends 0 to clear a stored limit; an untouched field sends nothing', () => {
  expect(updatePolicyInput(stored('5'), stored(''))).toEqual({ sessionLimit: 0 });
  expect(updatePolicyInput(stored('5'), stored('0'))).toEqual({ sessionLimit: 0 });
  expect(updatePolicyInput(stored('5'), stored('5'))).toEqual({});
  expect(updatePolicyInput(stored(''), stored(''))).toEqual({});
  expect(updatePolicyInput(stored(''), stored('0'))).toEqual({});
  expect(updatePolicyInput(stored('5'), stored('12'))).toEqual({ sessionLimit: 12 });
});
