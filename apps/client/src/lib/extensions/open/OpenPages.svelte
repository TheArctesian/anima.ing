<script lang="ts">
  import { resolve } from '$app/paths';
  import { hubIsHosted } from '$lib/hosted/mark';
  import { useHub } from '$lib/hub/context';
  import Icon from '$lib/icons/Icon.svelte';
  import { useExtensions } from '../store.svelte';
  import { phonePages } from './open';

  // On a phone the Extensions page is the way to the pages that the bar has no place for (MOB-010).
  const store = useExtensions();
  const hub = useHub();
  const pages = $derived(phonePages({ projects: store.isOn('projects'), library: store.isOn('library'), vpn: !hubIsHosted(hub.address.origin) }));
</script>

{#if pages.length > 0}
<section class="open" aria-labelledby="open-pages">
  <h2 id="open-pages">Open</h2>
  <ul>
    {#each pages as page (page.label)}
      <li>
        <a href="{resolve(page.href)}{page.hash}">
          <Icon name={page.icon} />
          <span class="label">{page.label}</span>
          <Icon name="carbon:chevron-right" size="sm" />
        </a>
      </li>
    {/each}
  </ul>
</section>
{/if}

<style>
  .open {
    margin-block-end: var(--space-6);
  }

  h2 {
    margin: 0 0 var(--space-2);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  a {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-block-size: var(--space-12);
    border-block-end: var(--border-thin) solid var(--border-subtle);
    color: var(--text);
    text-decoration: none;
  }

  a :global(.icon) {
    color: var(--text-tertiary);
  }

  .label {
    flex: 1;
  }

  a:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: var(--border-focus);
  }
</style>
