<script lang="ts">
  import { page } from '$app/state';
  import { untrack } from 'svelte';
  import { workspaceHost, type Entry } from './context';

  const { content: Content, frame }: Omit<Entry, 'path'> = $props();
  const register = workspaceHost();
  // Capture the path once. An outgoing page must never register the incoming URL.
  $effect.pre(() => {
    if (register) untrack(() => register({ path: page.url.pathname, content: Content, ...(frame && { frame }) }));
  });
</script>

{#if !register}
  <Content />
{/if}
