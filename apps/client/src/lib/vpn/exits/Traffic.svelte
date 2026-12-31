<script lang="ts">
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import { untrack } from 'svelte';
  import type { Traffic } from '$lib/desktop/link/exit';

  let { sample, lookup }: { sample: Traffic; lookup: boolean } = $props();
  let last: Traffic | undefined;
  let down = $state(0);
  let up = $state(0);

  let series = $state<number[][]>([]);
  const peak = $derived(Math.max(1, ...series.flat()));
  function points(channel: number): string {
    return series.map((pair, i) => i * 300 / Math.max(1, series.length - 1) + ',' + (39 - 37 * pair[channel] / peak)).join(' ');
  }

  $effect(() => {
    if (last && last.seconds === sample.seconds) return;
    if (last && sample.seconds > last.seconds) {
      const interval = sample.seconds - last.seconds;
      down = Math.max(0, sample.download - last.download) / interval;
      up = Math.max(0, sample.upload - last.upload) / interval;
    }
    series = [...untrack(() => series).slice(-59), [down, up]];
    last = sample;
  });

  function size(bytes: number): string {
    const unit = Math.min(4, Math.floor(Math.log2(Math.max(1, bytes)) / 10));
    return (bytes / 1024 ** unit).toFixed(unit ? 1 : 0) + ' ' + ['B', 'KiB', 'MiB', 'GiB', 'TiB'][unit];
  }

  const duration = $derived([Math.floor(sample.seconds / 3600), Math.floor(sample.seconds / 60) % 60, sample.seconds % 60]
    .map((value) => String(value).padStart(2, '0')).join(':'));
</script>

<div class="meter">
  <div><span><Odometer value={duration} />{#if sample.latency} · <Odometer value={sample.latency} /> ms{/if}</span>
    <small>{#if lookup}Exit IP · {sample.address || (sample.seconds < 11 ? 'Checking…' : 'Unavailable')}{:else}Connected time{/if}</small>
  </div>
  <div><span>↓ <Odometer value={size(down)} />/s</span><small><Odometer value={size(sample.download)} /> received</small></div>
  <div><span>↑ <Odometer value={size(up)} />/s</span><small><Odometer value={size(sample.upload)} /> sent</small></div>
  <svg viewBox="0 0 300 40" role="img" aria-label="Recent download and upload rates">
    <path d="M0 10H300 M0 20H300 M0 30H300" stroke="var(--border-subtle)" stroke-width="1" />
    <polyline points={points(0)} stroke="var(--accent)" />
    <polyline points={points(1)} stroke="var(--status-up)" />
  </svg>
</div>

<style>
  svg { inline-size: 100%; max-block-size: 3rem; fill: none; stroke-width: 2; }
  .meter {
    display: grid;
    align-items: center;
    grid-template-columns: 1.4fr 1fr 1fr 2fr;
    gap: var(--space-3);
    padding: var(--space-4) var(--space-5);
    border-top: var(--border-thin) solid var(--border-subtle);
    font-variant-numeric: tabular-nums;
  }
  .meter div:nth-child(2) span { color: var(--accent); }
  .meter div:nth-child(3) span { color: var(--status-up); }
  small { display: block; margin-top: var(--space-1); font-size: var(--text-sm); color: var(--text-secondary); overflow-wrap: anywhere; }
  @container vpn (width < 42rem) {
    .meter { grid-template-columns: 1fr 1fr; font-size: var(--text-sm); padding: var(--space-3); gap: var(--space-2); }
    .meter div:first-child { grid-column: 1 / -1; display: flex; justify-content: space-between; align-items: baseline; gap: var(--space-2); }
    svg { display: none; }
  }
</style>
