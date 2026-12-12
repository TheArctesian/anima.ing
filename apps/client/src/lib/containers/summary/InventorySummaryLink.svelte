<script lang="ts">
  import { resolve } from '$app/paths';
  import { inventoryIdentity } from './api';

  const { machine, container, name, title }: { machine: string; container: string; name: string; title?: string } = $props();
</script>

{#if inventoryIdentity(machine, container)}
  <a href={resolve('/hosting/machines/[machine]/containers/[container]', { machine, container })} {title}>{name}</a>
{:else}
  <span {title}>{name}</span>
{/if}

<style>
  a { color: var(--accent); text-underline-offset: 0.15em; }
</style>
