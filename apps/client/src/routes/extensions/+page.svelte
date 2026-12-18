<script lang="ts">
  import { onMount } from 'svelte';
  import { supportsExit } from '$lib/desktop/link/exit';
  import FormButton from '$lib/forms/FormButton.svelte';
  import InternetExit from '$lib/vpn/InternetExit.svelte';
  import ExtensionsSection from '$lib/extensions/ExtensionsSection.svelte';
  import { storedView, storeView, type ExtensionsView } from '$lib/extensions/marks';
  import Segmented from '$lib/forms/segmented/Segmented.svelte';
  import { resolve as entrance } from '$lib/motion/roles/resolve';
  import PageHeader from '$lib/page/PageHeader.svelte';
  import OpenPages from '$lib/extensions/open/OpenPages.svelte';
  import { phoneLayout } from '$lib/nav/phone/layout.svelte';

  let vpn = $state(false);
  let desktop = $state(false);
  onMount(() => { desktop = supportsExit(); });

  const VIEWS = [
    { value: 'list', label: 'List' },
    { value: 'grid', label: 'Grid' },
  ] as const;
  const storage = typeof localStorage === 'undefined' ? undefined : localStorage;
  let view = $state<ExtensionsView>(storedView(storage));
</script>

<!-- EXT-001: the extensions have a page of their own, beside Settings in the bar, as a list or as a grid; the choice
     stays on this device (operator, 2026-11-19). On a phone it also opens the pages that the bar has no place for (MOB-010). -->
{#if vpn}
  <InternetExit onback={() => { vpn = false; }} />
{:else}
  <div class="head" {@attach entrance()}>
    <PageHeader title="Extensions">
      {#snippet actions()}
        {#if desktop}
          <FormButton icon="carbon:vpn" onclick={() => { vpn = true; }}>System VPN</FormButton>
        {/if}
        <Segmented label="View" size="sm" options={VIEWS} bind:value={view} onchange={(next) => { storeView(storage, next); }} />
      {/snippet}
    </PageHeader>
  </div>
  <div class="page">
    {#if phoneLayout()}<OpenPages />{/if}
    <ExtensionsSection {view} />
  </div>
{/if}

<style>
  .head {
    margin-block-end: var(--space-6);
  }

  /* The list and the tiles use the width of the page: the control of a row lines up with the control of the view in the
     head, and the line of words of an extension is cut only where the page ends. */
  .page {
    min-inline-size: 0;
  }
</style>
