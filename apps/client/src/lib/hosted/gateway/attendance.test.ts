import { expect, it, vi } from 'vitest';
import { createAttendance, type Act } from './attendance';

const MINUTE = 60_000;

/** An attendance on a clock that the test moves, and what a page would send by itself. */
function page() {
  let now = 1_000;
  const tell = vi.fn();
  const attendance = createAttendance(() => now);
  const act = (event: Partial<Act> & { type: string }) => attendance.saw({ isTrusted: true, ...event }, tell);
  return { attendance, tell, act, pass: (ms: number) => { now += ms; } };
}

it('SF-239: a page says that a person is there for one minute after an act, and not before one', () => {
  const { attendance, act, pass } = page();
  expect(attendance.attended()).toBe(false);
  act({ type: 'keydown' });
  expect(attendance.attended()).toBe(true);
  pass(MINUTE);
  expect(attendance.attended()).toBe(true);
  pass(1);
  expect(attendance.attended()).toBe(false);
});

it.each(['pointerdown', 'keydown', 'wheel', 'touchstart'])('SF-239: %s is an act of a person', (type) => {
  const { attendance, act } = page();
  act({ type });
  expect(attendance.attended()).toBe(true);
});

it('SF-239: only a pointer that moves on the screen is an act: a page that changes below it sends the event too', () => {
  const { attendance, act } = page();
  act({ type: 'pointermove', screenX: 5, screenY: 5 });
  act({ type: 'pointermove', screenX: 5, screenY: 5 });
  expect(attendance.attended()).toBe(false);
  act({ type: 'pointermove', screenX: 6, screenY: 5 });
  expect(attendance.attended()).toBe(true);
});

it('SF-239: an event that the page made itself is no act', () => {
  const { attendance, act, tell } = page();
  act({ type: 'keydown', isTrusted: false });
  expect(attendance.attended()).toBe(false);
  expect(tell).not.toHaveBeenCalled();
});

it('SF-239: a person who works where no request goes, as in a terminal, is told to the hub once a minute', () => {
  const { attendance, act, tell, pass } = page();
  act({ type: 'keydown' });
  act({ type: 'keydown' });
  expect(tell).toHaveBeenCalledOnce();
  pass(MINUTE - 1);
  act({ type: 'keydown' });
  expect(tell).toHaveBeenCalledOnce();
  pass(1);
  act({ type: 'keydown' });
  expect(tell).toHaveBeenCalledTimes(2);
  // A request of the page that said it in the meantime counts too.
  pass(MINUTE / 2);
  attendance.attended();
  pass(MINUTE / 2);
  act({ type: 'keydown' });
  expect(tell).toHaveBeenCalledTimes(2);
});

it('SF-239: a page is unused five minutes after the last act, or after it opened', () => {
  const { attendance, act, pass } = page();
  pass(4 * MINUTE);
  expect(attendance.unused()).toBe(false);
  act({ type: 'keydown' });
  pass(5 * MINUTE - 1);
  expect(attendance.unused()).toBe(false);
  pass(1);
  expect(attendance.unused()).toBe(true);
});
