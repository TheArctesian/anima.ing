<script lang="ts">
  import type { Traffic } from '$lib/desktop/link/exit';

  let { sample, lookup }: { sample: Traffic; lookup: boolean } = $props();
  let last: Traffic | undefined;
  let down = $state(0);
  let up = $state(0);

  $effect(() => {
    if (last && last.seconds === sample.seconds) return;
    if (last && sample.seconds > last.seconds) {
      const interval = sample.seconds - last.seconds;
      down = Math.max(0, sample.download - last.download) / interval;
      up = Math.max(0, sample.upload - last.upload) / interval;
    }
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
  <div><span>↓ {size(down)}/s</span><small>{size(sample.download)} received</small></div>
  <div><span>↑ {size(up)}/s</span><small>{size(sample.upload)} sent</small></div>
</div>
<small>Connected for {duration}</small>
{#if lookup}
  <small>Exit IP · {sample.address || (sample.seconds < 11 ? 'Checking…' : 'Unavailable')}</small>
{/if}

<style>
  .meter { display: grid; grid-template-columns: 1fr 1fr; gap: var(--space-2); font-size: var(--text-sm); }
  .meter, small { font-variant-numeric: tabular-nums; }
  small { display: block; color: var(--text-secondary); overflow-wrap: anywhere; }
</style>
