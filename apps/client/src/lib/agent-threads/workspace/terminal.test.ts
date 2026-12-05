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
