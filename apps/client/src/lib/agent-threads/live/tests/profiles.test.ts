import { expect, it } from 'vitest';
import { outcomeFrom } from '../run';
import { refusedFrom } from '../refusals';

const USUAL = { program: 'claude_code', handle: 'usual', default: false };
const WORK = { program: 'claude_code', handle: 'work', description: 'Work account', folder: '/home/me/.claude-work', default: true };

it('au16_r784 reads the profiles of the runner, the usual folder with no folder', () => {
  expect(outcomeFrom({ outcome: 'profiles', profiles: [USUAL, WORK] })).toEqual({
    outcome: 'profiles',
    profiles: [
      { program: 'claude_code', handle: 'usual', description: null, folder: null, default: false },
      { program: 'claude_code', handle: 'work', description: 'Work account', folder: '/home/me/.claude-work', default: true },
    ],
  });
});

it('au16_r784 refuses a list with a row of no known program, no handle, or more rows than the runner keeps', () => {
  expect(outcomeFrom({ outcome: 'profiles', profiles: [USUAL, { ...WORK, program: 'gemini' }] })).toBeNull();
  expect(outcomeFrom({ outcome: 'profiles', profiles: [{ ...WORK, handle: '' }] })).toBeNull();
  expect(outcomeFrom({ outcome: 'profiles', profiles: Array.from({ length: 9 }, () => USUAL) })).toBeNull();
  expect(outcomeFrom({ outcome: 'profiles', profiles: 'work' })).toBeNull();
});

it('au16_r784 knows the two refusals of a profile, and keeps the words that the runner said', () => {
  expect(refusedFrom({ refusal: 'unknown_profile' })).toEqual({ outcome: 'refused', why: 'unknown_profile' });
  expect(refusedFrom({ refusal: 'profile', said: 'That handle is taken.' })).toEqual({ outcome: 'refused', why: 'profile', said: 'That handle is taken.' });
});
