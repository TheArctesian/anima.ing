import { describe, expect, it } from 'vitest';
import { canExclude, workLine } from './work';

const NOW = new Date('2026-12-05T12:00:00Z');
const time = (at: Date) => at.toISOString().slice(11, 16);
const on = { onAtMachine: true, onInHub: true, heldOffUntil: null, excluded: false };

describe('workLine (USE-004)', () => {
  it('says the machine wins when it is off there, whatever the hub says', () => {
    const line = workLine({ ...on, onAtMachine: false, onInHub: false }, NOW, time);
    expect(line).toEqual({ text: 'Off at the machine. Only the machine can turn it on:', command: 'anima-daemon work on' });
  });

  it('tells the operator switch apart from the hold after failed work', () => {
    expect(workLine({ ...on, onInHub: false }, NOW, time).text).toBe('Off in the hub. The hub gives it no work.');
    expect(workLine({ ...on, heldOffUntil: '2026-12-05T12:20:00Z' }, NOW, time).text).toBe(
      'The hub holds it off after failed work until 12:20.',
    );
  });

  it('reads a hold that ended as on', () => {
    expect(workLine({ ...on, heldOffUntil: '2026-12-05T11:59:00Z' }, NOW, time).text).toBe('On. The hub gives it work.');
  });

  it('says so when the machine never asked, and then no exclusion can be set (ROU-006)', () => {
    expect(workLine(null, NOW, time).text).toBe('This machine has not asked the hub for work yet.');
    expect(canExclude(null)).toBe(false);
    expect(canExclude(on)).toBe(true);
  });
});
