<script lang="ts">
  import { onMount } from 'svelte';
  import { PRESETS } from '../viewport';

  const { url, preset, busy, focusOnMount = false, onNavigate, onPreset }: {
    url: string; preset: string; busy: boolean; focusOnMount?: boolean;
    onNavigate: (address: string) => void; onPreset: (preset: string) => void;
  } = $props();
  let typed = $state<string>();
  let field = $state<HTMLInputElement>();
  onMount(() => { if (focusOnMount) field?.focus(); });
  $effect(() => { void url; typed = undefined; });

  function submit(event: SubmitEvent): void {
    event.preventDefault();
    if (typed !== undefined) onNavigate(typed);
  }
</script>

<form onsubmit={submit} class="address">
  <input bind:this={field} aria-label="Preview address" spellcheck={false} autocomplete="off" value={typed ?? url}
    oninput={(event) => (typed = event.currentTarget.value)}
    onkeydown={(event) => { if (event.key === 'Escape') { typed = undefined; event.currentTarget.blur(); } }} />
  <button type="submit" disabled={busy || typed === undefined}>Go</button>
  <select aria-label="Preview viewport" value={preset} onchange={(event) => onPreset(event.currentTarget.value)}>
    <option value="">Fit panel</option>
    {#each PRESETS as device (device.id)}<option value={device.id}>{device.label}</option>{/each}
  </select>
</form>

<style>
  .address { display: flex; flex-wrap: wrap; gap: var(--space-1); }
  input, select, button { min-block-size: var(--control-sm); min-inline-size: 0; background: var(--surface-raised); border: var(--border-thin) solid var(--code-line); border-radius: var(--radius-md); color: var(--text); padding-inline: var(--space-2); }
  input { flex: 1 1 16ch; }
  select { max-inline-size: 100%; }
</style>
