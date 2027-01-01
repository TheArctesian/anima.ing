<script lang="ts">
  import type { Snippet } from 'svelte';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { useExtensions } from '$lib/extensions/store.svelte';

  const { children }: { children: Snippet } = $props();
  const extensions = useExtensions();
  // An address of Code opens the page with its switch (EXT-023).
  $effect(() => {
    if (extensions.status !== 'loading' && !extensions.codeOn) void goto(resolve('/extensions'), { replaceState: true });
  });
</script>

{#if extensions.codeOn}
  {@render children()}
{/if}
