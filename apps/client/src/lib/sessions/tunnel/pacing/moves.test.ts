import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { DRAIN_CHECK_MS, paceMoves } from './moves';

function paced() {
  const sent: string[] = [];
  let buffered = 0;
  const pace = paceMoves(
    { send: (elements) => sent.push(elements.join(' ')), buffered: () => buffered },
    { set: (callback, ms) => setTimeout(callback, ms), clear: (handle) => clearTimeout(handle as number) },
  );
  return {
    pace,
    sent,
    fill: (bytes: number) => {
      buffered = bytes;
    },
  };
}

const move = (x: number, y: number, mask = 0) => ['mouse', String(x), String(y), String(mask)];

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

it('TRL-007: a move goes at once while the socket holds no bytes', () => {
  const { pace, sent } = paced();
  pace.send(move(1, 1));
  pace.send(move(2, 2));
  expect(sent).toEqual(['mouse 1 1 0', 'mouse 2 2 0']);
});

it('TRL-007: while the socket holds bytes only the newest move waits, and it goes when the socket is empty', async () => {
  const { pace, sent, fill } = paced();
  fill(4096);
  for (let x = 1; x <= 50; x += 1) pace.send(move(x, x));
  await vi.advanceTimersByTimeAsync(DRAIN_CHECK_MS * 10);
  expect(sent).toEqual([]);
  fill(0);
  await vi.advanceTimersByTimeAsync(DRAIN_CHECK_MS);
  expect(sent).toEqual(['mouse 50 50 0']);
  await vi.advanceTimersByTimeAsync(DRAIN_CHECK_MS * 10);
  expect(sent).toHaveLength(1);
});

it('TRL-007: a button change goes at once, after the newest move, even while the socket holds bytes', () => {
  const { pace, sent, fill } = paced();
  fill(4096);
  pace.send(move(1, 1));
  pace.send(move(9, 9));
  pace.send(move(9, 9, 1));
  pace.send(move(9, 9, 0));
  expect(sent).toEqual(['mouse 9 9 0', 'mouse 9 9 1', 'mouse 9 9 0']);
});

it('TRL-007: a drag holds its moves too, and the release goes after the newest of them', () => {
  const { pace, sent, fill } = paced();
  pace.send(move(1, 1, 1));
  fill(4096);
  pace.send(move(2, 2, 1));
  pace.send(move(3, 3, 1));
  pace.send(move(3, 3, 0));
  expect(sent).toEqual(['mouse 1 1 1', 'mouse 3 3 1', 'mouse 3 3 0']);
});

it('TRL-007: each wheel step and each key go in order, after the newest move', () => {
  const { pace, sent, fill } = paced();
  fill(4096);
  pace.send(move(5, 5));
  pace.send(move(6, 6, 8));
  pace.send(move(6, 6, 0));
  pace.send(move(7, 7));
  pace.send(['key', '97', '1']);
  pace.send(['key', '97', '0']);
  expect(sent).toEqual(['mouse 5 5 0', 'mouse 6 6 8', 'mouse 6 6 0', 'mouse 7 7 0', 'key 97 1', 'key 97 0']);
});

it('TRL-007: other instructions go at once and keep the move that waits', async () => {
  const { pace, sent, fill } = paced();
  fill(4096);
  pace.send(move(4, 4));
  pace.send(['size', '0', '800', '600']);
  expect(sent).toEqual(['size 0 800 600']);
  fill(0);
  await vi.advanceTimersByTimeAsync(DRAIN_CHECK_MS);
  expect(sent).toEqual(['size 0 800 600', 'mouse 4 4 0']);
});

it('RA-060: after the tunnel went, the move that waits is dropped and nothing more goes', async () => {
  const { pace, sent, fill } = paced();
  fill(4096);
  pace.send(move(4, 4));
  pace.stop();
  fill(0);
  pace.send(['key', '97', '1']);
  await vi.advanceTimersByTimeAsync(DRAIN_CHECK_MS * 10);
  expect(sent).toEqual([]);
});
