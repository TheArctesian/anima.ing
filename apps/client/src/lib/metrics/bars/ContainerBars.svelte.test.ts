// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it } from 'vitest';
import type { BarReadings } from './bars';
import { GPU, readings } from './bars.fixture';
import MetricBars from './MetricBars.svelte';

it('HMD-073: a hosted hub moves from waiting to a memory limit and drops stale capacity when bytes disappear', async () => {
  const props = $state({
    source: 'DAEMON' as const, container: true,
    readings: null as BarReadings | null, memoryBytes: null as number | null,
  });
  const app = mount(MetricBars, { target: document.body, props });
  try {
    flushSync();
    expect(document.body.textContent).toContain('Waiting for metrics');
    expect(document.querySelector('[role="meter"]')).toBeNull();
    props.readings = readings({ cpuPercent: 18, memoryPercent: 50, diskPercent: 90, vramPercent: 80, vramGpu: GPU });
    flushSync();
    const meters = [...document.querySelectorAll('[role="meter"]')];
    expect(meters.map(node => node.getAttribute('aria-label'))).toEqual(['CPU', 'Memory']);
    const memory = meters[1];
    expect(memory.getAttribute('aria-valuetext')).toBe('50 %');
    props.memoryBytes = 1024 ** 3;
    flushSync();
    expect(memory.isConnected).toBe(true);
    expect(memory.textContent).toContain('1.0 of 2.0 GiB');
    expect(memory.getAttribute('aria-valuetext')).toBe('1.0 of 2.0 GiB, 50 %');
    props.readings = readings({ memoryPercent: 95 });
    props.memoryBytes = null;
    flushSync();
    expect(memory.getAttribute('aria-valuenow')).toBe('95');
    expect(memory.getAttribute('aria-valuetext')).toBe('95 %, degraded');
    expect(memory.textContent).not.toContain('GiB');
    expect(memory.querySelector('.warn')?.getAttribute('aria-hidden')).toBe('true');
  } finally {
    await unmount(app);
  }
});
