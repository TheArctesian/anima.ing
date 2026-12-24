<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { Globe } from './globe';
  import { MAX_ZOOM, MIN_ZOOM } from './zoom';

  const { globe, zoom, reset }: { globe: Globe | undefined; zoom: number; reset: () => void } = $props();
</script>

<div class="atlas-zoom" role="group" aria-label="Zoom">
  <FormButton size="sm" tone="ghost" icon="carbon:add" label="Zoom in" aria-disabled={globe === undefined || zoom >= MAX_ZOOM} onclick={() => { globe?.zoomBy(1); }} />
  <FormButton size="sm" tone="ghost" icon="carbon:subtract" label="Zoom out" aria-disabled={globe === undefined || zoom <= MIN_ZOOM} onclick={() => { globe?.zoomBy(-1); }} />
  <FormButton size="sm" tone="ghost" onclick={reset}>World</FormButton>
</div>
