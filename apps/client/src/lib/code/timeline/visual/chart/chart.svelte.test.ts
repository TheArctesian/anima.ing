// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from 'vitest';
import { mount, tick, unmount } from 'svelte';
import ReplyChart from './ReplyChart.svelte';
import { chart, type ChartSelection } from './chart';

const fixture = {
  title: 'Search latency',
  unit: 'ms',
  categories: ['Cold', 'Warm'],
  series: [{ label: 'Before', values: [125, 42] }, { label: 'After', values: [92, null] }],
  fallback: 'Cold search decreased from 125 ms to 92 ms.',
};

let view: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (view !== undefined) await unmount(view);
  view = undefined;
  document.body.replaceChildren();
});

describe('first-party chart replies', () => {
  it('keeps text when the model emits unavailable or malformed data', () => {
    expect(chart(JSON.stringify(fixture), false)).toEqual({ kind: 'unavailable', fallback: '' });
    expect(chart(JSON.stringify({ ...fixture, series: [{ label: 'Before', values: [125] }] }), true))
      .toEqual({ kind: 'unavailable', fallback: fixture.fallback });
  });

  it('offers the exact selected data points and leaves missing values visible in the table', async () => {
    const selected = vi.fn<(value: ChartSelection) => boolean>(() => true);
    const parsed = chart(JSON.stringify(fixture), true);
    if (parsed.kind !== 'chart') throw new Error('The test chart could not be read.');
    view = mount(ReplyChart, { target: document.body, props: { chart: parsed.chart, onSelection: selected } });
    await tick();

    const buttons = Array.from(document.querySelectorAll('button'));
    buttons.find((button) => button.getAttribute('aria-label') === 'After, Cold, 92 ms')?.click();
    await tick();
    expect(buttons.find((button) => button.getAttribute('aria-label') === 'After, Cold, 92 ms')?.getAttribute('aria-pressed')).toBe('true');
    expect(selected).not.toHaveBeenCalled();
    buttons.find((button) => button.textContent?.trim() === 'Add selected points to chat')?.click();
    await tick();

    expect(selected).toHaveBeenCalledWith({
      title: 'Search latency',
      unit: 'ms',
      points: [{ series: 'After', category: 'Cold', value: 92 }],
    });
    expect(document.querySelector('table')?.textContent).toContain('No value');
    expect(document.querySelector('table')?.textContent).toContain('125 ms');

    selected.mockClear();
    buttons.find((button) => button.getAttribute('aria-label') === 'Select series Before')?.click();
    await tick();
    buttons.find((button) => button.textContent?.trim() === 'Add selected points to chat')?.click();
    await tick();
    expect(selected).toHaveBeenCalledWith({
      title: 'Search latency',
      unit: 'ms',
      points: [{ series: 'Before', category: 'Cold', value: 125 }, { series: 'Before', category: 'Warm', value: 42 }],
    });
  });
});
