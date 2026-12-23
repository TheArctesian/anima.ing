import { expect, it } from 'vitest';
import { coalesced } from './coalesce';

function slowRun() {
  const finishers: (() => void)[] = [];
  const run = () =>
    new Promise<void>((resolve) => {
      finishers.push(resolve);
    });
  return { run, finishers };
}

const turn = async () => {
  for (let round = 0; round < 4; round += 1) await Promise.resolve();
};

it('coalesced: after a run ends, the next call runs at once', async () => {
  const { run, finishers } = slowRun();
  const call = coalesced(run, () => false);
  void call();
  finishers[0]?.();
  await turn();
  void call();
  expect(finishers).toHaveLength(2);
});
