import { describe, expect, it } from 'vitest';
import { DeviceShown } from './shown.svelte';

describe('DeviceShown (TH144)', () => {
  it('opens beside one thread only, after the workspace is cleared', () => {
    const device = new DeviceShown();
    const cleared: string[] = [];
    device.toggle('a', () => cleared.push('a'));
    expect(cleared).toEqual(['a']);
    expect(device.of('a')).toBe(true);
    expect(device.of('b')).toBe(false);
    expect(device.of(null)).toBe(false);
  });

  it('closes on a second toggle of the same thread and moves on a toggle of another', () => {
    const device = new DeviceShown();
    device.toggle('a', () => undefined);
    device.toggle('b', () => device.close());
    expect(device.of('a')).toBe(false);
    expect(device.of('b')).toBe(true);
    device.toggle('b', () => undefined);
    expect(device.of('b')).toBe(false);
  });

  it('stays closed when the clear step closes it while it shows', () => {
    const device = new DeviceShown();
    device.toggle('a', () => undefined);
    device.toggle('a', () => device.close());
    expect(device.of('a')).toBe(false);
  });
});
