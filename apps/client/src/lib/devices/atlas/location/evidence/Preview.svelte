<script lang="ts">
  import type { SharedMap } from '../shared.svelte';
  import { position } from './position';
  import { coordinates, describe, uncertainty, words } from './words';

  let { shared, device }: { shared: SharedMap; device: string } = $props();
  const entry = $derived(shared.byId.get(device));
  const point = $derived(entry && position(entry, shared.now, device));
  const pin = $derived(shared.overrides[device]);
  const time = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'medium' });
</script>

<div class="preview">
  {#if shared.loading}
    <span>{words.loading}</span>
  {:else if shared.unavailable}
    <span>{words.offline}</span>
  {:else if entry}
    {#if pin}
      <strong>{words.manual} · {pin.name} · {coordinates(pin.latitude, pin.longitude)}</strong>
    {/if}
    <span>{words.automatic} · {point || !['current', 'last-known'].includes(entry.locationStatus)
      ? describe(words.status, entry.locationStatus) : words.expired}</span>
    {#if point && entry.accuracy !== null}
      <span>{coordinates(point.latitude, point.longitude)} · ±{uncertainty(entry.accuracy)}</span>
      <span>{describe(words.sources, entry.source ?? '—')} · {describe(words.confidence, entry.confidence)}</span>
      {#if entry.observedAt}
        <time datetime={entry.observedAt}>{time.format(new Date(entry.observedAt))}</time>
      {/if}
      {#if entry.inherited}<span>{words.inherited}</span>{/if}
    {:else if ['withdrawn', 'waiting', 'unavailable'].includes(entry.locationStatus)}
      <span>{words.permission}</span>
    {/if}
    <span>{entry.shareLocation ? words.shared : words.private}</span>
  {:else}
    <span>{words.missing}</span>
  {/if}
</div>

<style>
  .preview {
    display: grid;
    gap: var(--space-1);
    min-inline-size: 0;
    overflow-wrap: anywhere;
    font-size: var(--text-sm);
    color: var(--text-secondary);
    font-variant-numeric: tabular-nums;
  }

  strong { color: var(--text); }
</style>
