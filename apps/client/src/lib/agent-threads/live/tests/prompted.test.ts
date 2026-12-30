// The newest prompt of a thread decides whether a settle still holds (TH61).
import { expect, it } from 'vitest';
import { frame, rowFrame, stateFrame } from './frames.fixture';
import { runRowFrom } from '../run';
import { applied, begun, promptedAt } from '../timeline';

const at = (time: string): Date => new Date(`2026-11-20T${time}:00Z`);
const row = (more: Record<string, unknown> = {}) => runRowFrom(rowFrame('idle', more)) ?? expect.fail('a row');

it('knows a prompt from before the app opened, and takes the newer of the two', () => {
  const opened = begun(row({ prompted: '2026-11-20T11:00:00Z' }), at('12:00'));
  expect(promptedAt(opened)).toEqual(at('11:00'));
  const prompted = applied(opened, frame(1, { change: 'prompt', text: 'Go on', source: 'local' }), at('12:30'));
  expect(promptedAt(prompted)).toEqual(at('12:30'));
  expect(promptedAt(begun(row(), at('12:00')))).toBeNull();
  expect(promptedAt(begun(row({ prompted: 'soon' }), at('12:00')))).toBeNull();
});

it('a row said again in the same state is no work', () => {
  const thread = begun(row(), at('12:00'));
  const again = applied(thread, stateFrame(1, 'idle', { title: 'Renamed' }), at('13:00'));
  expect(again.last).toEqual(at('12:00'));
  expect(again.row.title).toBe('Renamed');
  expect(applied(again, stateFrame(2, 'working'), at('14:00')).last).toEqual(at('14:00'));
});
