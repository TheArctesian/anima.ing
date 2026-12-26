<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import { formatBytes } from '$lib/metrics/units';
  import LoadingState from '$lib/states/LoadingState.svelte';
  import type { LibraryVariant } from './api';
  import type { LibraryStore } from './store.svelte';
  import VariantEndpoint from './VariantEndpoint.svelte';

  const { store, variant }: { store: LibraryStore; variant: LibraryVariant } = $props();
  const manifest = $derived(store.manifest);
  const selected = $derived(manifest.status === 'ready'
    ? manifest.model.variants.find((item) => item.address === variant.address)
    : undefined);
</script>

<section class="files" aria-label="Files for {variant.address}">
  <h3>Variant files</h3>
  <dl>
    <dt>Address</dt><dd><code>{variant.address}</code></dd>
    {#if selected !== undefined}
      <dt>Source repository</dt><dd>{selected.sourceRepository}</dd>
      <dt>Revision</dt><dd><code>{selected.revision}</code></dd>
    {/if}
  </dl>
  {#if manifest.status === 'loading' || manifest.status === 'idle'}
    <LoadingState label="Reading variant files" />
  {:else if manifest.status === 'failed' || selected === undefined}
    <div class="problem">
      <p role="status">{manifest.status === 'failed' ? manifest.reason : 'The hub did not return files for this variant.'}</p>
      <FormButton size="sm" reflow onclick={() => void store.readManifest()}>Read again</FormButton>
    </div>
  {:else if selected.files.length === 0}
    <p>The hub lists no files for this variant.</p>
  {:else}
    <ul>
      {#each selected.files as file (file.path)}
        <li>
          <span class="path">{file.path}</span><span>{formatBytes(file.sizeBytes)}</span>
          <span class="hash">SHA-256 <code>{file.sha256}</code></span>
        </li>
      {/each}
    </ul>
  {/if}
</section>
{#key variant.address}
  <VariantEndpoint calls={store.endpoints} address={variant.address} />
{/key}

<style>
  .files {
    display: grid;
    gap: var(--space-2);
    min-inline-size: 0;
    padding: var(--space-3) var(--space-4) 0;
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  h3 {
    margin: 0;
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  dl {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: var(--space-1) var(--space-3);
    margin: 0;
  }

  dt,
  p,
  li > span:nth-child(2) {
    color: var(--text-secondary);
  }

  dd,
  p,
  ul {
    margin: 0;
  }

  dd,
  code,
  .path {
    overflow-wrap: anywhere;
  }

  code {
    font-family: var(--font-mono);
  }

  ul {
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: var(--space-1) var(--space-3);
    padding-block: var(--space-2);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  .hash {
    grid-column: 1 / -1;
    color: var(--text-secondary);
  }

  @container (max-width: 20rem) {
    .files {
      grid-template-columns: minmax(0, 1fr);
      padding-inline: var(--space-2);
      overflow-wrap: anywhere;
    }

    dl,
    li {
      grid-template-columns: minmax(0, 1fr);
    }

    dt:not(:first-child) {
      margin-block-start: var(--space-2);
    }
  }

  .problem {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
</style>
