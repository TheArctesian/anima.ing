<script lang="ts">
  import { onMount } from 'svelte';
  import { useHub } from '$lib/hub/context';
  import { SharedMap } from '../shared.svelte';
  import RemovePins from './RemovePins.svelte';
  import Preview from './Preview.svelte';
  import { words } from './words';

  let { device }: { device: string } = $props();
  const shared = new SharedMap(useHub());
  onMount(() => shared.watch());
</script>

<section aria-label={words.automatic}>
  <Preview {shared} {device} />
  {#key device}<RemovePins {shared} {device} />{/key}
</section>

<style>
  section {
    display: grid;
    gap: var(--space-2);
    min-inline-size: 0;
    padding-block: var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }
</style>
