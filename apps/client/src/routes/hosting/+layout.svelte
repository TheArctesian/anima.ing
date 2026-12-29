<script lang="ts">
  import type { Snippet } from 'svelte';
  import { page } from '$app/state';
  import { workspaceHost } from '$lib/page/workspace/context';
  import { HOSTING_SECTIONS } from '$lib/hosting/sections/sections';
  import HostingFrame from './HostingFrame.svelte';

  const { children }: { children: Snippet } = $props();
  const host = workspaceHost();
  const retained = $derived(host && (HOSTING_SECTIONS.some((section) => section.path === page.route.id && !section.projects) ||
    ['/hosting/[section=copies]', '/hosting/install-history', '/hosting/machines/[machine]',
      '/hosting/machines/[machine]/containers/[container]', '/hosting/storage/[machine]/volume'].includes(page.route.id ?? '')));
</script>

{#if retained}
  {@render children()}
{:else}
  <HostingFrame>{@render children()}</HostingFrame>
{/if}
