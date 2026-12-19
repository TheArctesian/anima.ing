import { expect, it } from 'vitest';
import { WindowClaims, type ClaimBus } from './claims';

/** Windows on one origin: each message reaches every other window. */
function origin() {
  const listeners = new Map<string, Set<(message: unknown) => void>>();
  const bus = (name: string): ClaimBus => ({
    post: (message) => {
      for (const [window, heard] of listeners) if (window !== name) for (const listener of heard) listener(message);
    },
    listen: (heard) => {
      const own = listeners.get(name) ?? new Set();
      listeners.set(name, own);
      own.add(heard);
      return () => own.delete(heard);
    },
  });
  return { window: (name: string) => new WindowClaims(bus(name), name), post: (from: string, message: unknown) => bus(from).post(message) };
}

it('RA-060: a newer window that opens a session takes it from each older window that holds it', () => {
  const windows = origin();
  const older = windows.window('older');
  const newer = windows.window('newer');
  const gave: string[] = [];
  older.hold('device-1 RDP', () => gave.push('older RDP'));
  older.hold('device-1 VNC', () => gave.push('older VNC'));
  newer.hold('device-1 RDP', () => gave.push('newer RDP')).claim();
  expect(gave).toEqual(['older RDP']);
});

it('RA-060: two tabs of one window never take a session from each other', () => {
  const windows = origin();
  const one = windows.window('one');
  const gave: string[] = [];
  one.hold('device-1 RDP', () => gave.push('first'));
  one.hold('device-1 RDP', () => gave.push('second')).claim();
  expect(gave).toEqual([]);
});

it('RA-060: a tab that went hears no more claims, and a message that is not a whole claim does nothing', () => {
  const windows = origin();
  const older = windows.window('older');
  const gave: string[] = [];
  const held = older.hold('device-1 RDP', () => gave.push('gone'));
  older.hold('device-1 VNC', () => gave.push('VNC'));
  for (const message of [null, 'claim', { type: 'claim', session: 'device-1 VNC' }, { type: 'open', window: 'w', session: 'device-1 VNC' }]) {
    windows.post('newer', message);
  }
  held.release();
  windows.window('newer').hold('device-1 RDP', () => undefined).claim();
  expect(gave).toEqual([]);
  windows.post('newer', { type: 'claim', window: 'newer', session: 'device-1 VNC' });
  expect(gave).toEqual(['VNC']);
});
