import { describe, expect, it } from 'vitest';
import { composeHome } from '../compose';
import { valueOf } from '../part';
import { NOW, reads } from '../reads.fixture';
import sample from './home.json';
import { MOST_BYTES, parseHome } from './parse';

const parsed = (change: Record<string, unknown> = {}) => parseHome(JSON.stringify({ ...sample, ...change }));

describe('the home answer of the console', () => {
  it('gives the sample back as it is, so both producers keep one shape', () => {
    expect(parsed()).toEqual({ ok: true, home: sample });
  });

  it('reads the home that this client makes', () => {
    const made = composeHome(reads(), NOW);
    expect(parseHome(JSON.stringify(made))).toEqual({ ok: true, home: made });
  });

  it.each([0, 2, '1', null, undefined])('refuses the schema %s', (schema) => {
    expect(parsed({ schema })).toEqual({ ok: false, reason: 'schema-unknown' });
  });

  it('ignores a member that it does not know', () => {
    expect(parsed({ later: { a: 1 }, work: { ...sample.work, value: { admission: 'open', later: 1 } } })).toEqual({ ok: true, home: sample });
  });

  it.each([
    ['home.apps', { apps: undefined }],
    ['home.readings.state', { readings: { state: 'good' } }],
    ['home.readings.at', { readings: { ...sample.readings, at: -1 } }],
    ['home.readings.value.cpu', { readings: { ...sample.readings, value: { cpu: 101 } } }],
    ['home.drives.reason', { drives: { state: 'unavailable' } }],
    ['home.backups.value', { backups: { state: 'known', at: 1, value: {} } }],
    ['home.needsYou.value.items[0].id', { needsYou: { state: 'known', at: 1, value: { items: [{ id: 'A b' }], more: 0, complete: true } } }],
    ['home.host', { host: 'x'.repeat(257) }],
  ])('refuses a wrong %s and names only its place', (path, change) => {
    expect(parsed(change)).toEqual({ ok: false, reason: 'shape', path });
  });

  it('refuses text that is not JSON or is over 64 KiB', () => {
    expect(parseHome('{')).toEqual({ ok: false, reason: 'not-json' });
    expect(parseHome(`"${'é'.repeat(MOST_BYTES / 2)}"`)).toEqual({ ok: false, reason: 'too-large' });
  });

  it('never keeps a sent ok when a required part was not read', () => {
    const health = { state: 'known', at: 1, value: { level: 'ok', reasons: [], notChecked: [] } };
    const found = parsed({ health, needsYou: { state: 'known', at: 1, value: { items: [], more: 0, complete: true } }, updates: { state: 'unavailable', reason: 'failed' } });
    expect(found.ok && valueOf(found.home.health)).toMatchObject({ level: 'unknown', notChecked: ['updates', 'backups'] });
  });

  it('keeps a worse level that the console found', () => {
    const health = { state: 'known', at: 1, value: { level: 'problem', reasons: ['machine-hot'], notChecked: [] } };
    const found = parsed({ health });
    expect(found.ok && valueOf(found.home.health)).toMatchObject({ level: 'problem', reasons: ['drive-watch', 'machine-hot'] });
  });
});
