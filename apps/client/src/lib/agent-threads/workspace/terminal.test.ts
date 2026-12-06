import { expect, it } from 'vitest';
import { outcomeFrom } from '../live/run';

it('TH49 accepts bounded raw bytes and a safe absolute terminal cursor from the runner', () => {
  const chunk = { kind: 'chunk', bytes: [0, 108, 255], next: 90, skipped: true, ended: false };
  const outcome = (terminal: unknown) => outcomeFrom({ outcome: 'local_terminal', terminal });
  expect(outcome(chunk)).toEqual({ outcome: 'local_terminal', terminal: { ...chunk, bytes: new Uint8Array([0, 108, 255]) } });
  for (const invalid of [
    { bytes: [0, 256] },
    { bytes: [1.2] },
    { bytes: new Array<number>(16_385).fill(0) },
    { next: Number.MAX_SAFE_INTEGER + 1 },
    { ended: null },
  ]) expect(outcome({ ...chunk, ...invalid })).toBeNull();
});

it('TH68 refuses ambiguous terminal IDs in project script history', () => {
  const terminal = '0190b000-0000-7000-8000-000000000066';
  const finished = '0190b000-0000-7000-8000-000000000067';
  const history = { kind: 'session_history', running: [terminal], completed: [finished] };
  const outcome = (terminal: unknown) => outcomeFrom({ outcome: 'local_terminal', terminal });
  expect(outcome(history)).toEqual({ outcome: 'local_terminal', terminal: history });
  expect(outcome({ ...history, completed: [terminal] })).toBeNull();
  expect(outcome({ ...history, running: [terminal, terminal] })).toBeNull();
});

it('TH68 retains an exact script exit and rejects malformed results', () => {
  const session = '0190b000-0000-7000-8000-000000000066';
  const outcome = (status: unknown) => outcomeFrom({ outcome: 'local_terminal', terminal: { kind: 'script_status', session, status } });
  const exact = { kind: 'exited', code: 7 };
  expect(outcome(exact)).toEqual({ outcome: 'local_terminal', terminal: { kind: 'script_status', session, status: exact } });
  for (const code of [undefined, '0', 1.5, -1, 256]) expect(outcome({ kind: 'exited', code })).toBeNull();
});
