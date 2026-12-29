<script lang="ts">
  import { usePublishing } from '$lib/builds/publishing.svelte';
  import { supportsExit } from '$lib/desktop/link/exit';
  import { hubIsHosted } from '$lib/hosted/mark';
  import { useHub } from '$lib/hub/context';
  import Icon from '$lib/icons/Icon.svelte';
  import { capabilities } from '$lib/platform/platform';
  import Row from '$lib/rows/Row.svelte';
  import { useExtensions } from '../store.svelte';
  import { phonePages } from './open';

  // On a phone the Extensions page is the way to the pages that the bar has no place for (MOB-010).
  const store = useExtensions();
  const hub = useHub();
  const publishing = usePublishing();
  const pages = $derived(phonePages({
    projects: store.isOn('projects'),
    library: store.isOn('library'),
    builds: capabilities().builds && publishing.on,
    systemVpn: store.vpnOn && supportsExit(),
    hubVpn: !hubIsHosted(hub.address.origin),
  }));
</script>

{#if pages.length > 0}
<section class="open" aria-labelledby="open-pages">
  <h2 id="open-pages">Open</h2>
  <ul>
    {#each pages as page (page.label)}
      <Row to={page.href} hash={page.hash} columns="auto minmax(0, 1fr)">
        <Icon name={page.icon} />
        <span>{page.label}</span>
      </Row>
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
</style>
