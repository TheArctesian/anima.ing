<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Switch from '$lib/forms/switch/Switch.svelte';
  import ModelDetail from '$lib/model-library/ModelDetail.svelte';
  import type { LibraryStore } from '$lib/model-library/store.svelte';
  import type { HubStore } from './store.svelte';

  /**
   * The selected repository of Hugging Face (Frame 14 of the hosting mockup). In the library: its variants with the fit of
   * each on the machines and Pull (the Library's own detail; FIT-005, PULL-001). Not in the library: Add to library
   * (LIBM-004). A repository of an organisation that is not trusted asks the person to confirm first, as its files come
   * from an owner that no one checked (SEC-C-009). Below: the setting of the community search.
   */
  const { store, library }: { store: HubStore; library: LibraryStore } = $props();
  const repository = $derived(store.repository);
  const model = $derived(repository === undefined ? null : store.modelOf(repository.repository));
  const libraryModel = $derived(model === null ? undefined : library.models.find((each) => each.name === model));

  $effect(() => {
    if (model !== null && library.selected !== model) library.select(model);
  });

  let confirming = $state(false);

  $effect(() => {
    void repository;
    confirming = false;
  });

  async function add(name: string, untrusted = false): Promise<void> {
    const added = await store.add(name, untrusted);
    confirming = false;
    if (added !== null) await library.load();
  }
</script>

<div class="column">
  {#if repository !== undefined}
    {#if libraryModel !== undefined}
      <ModelDetail store={library} model={libraryModel} />
    {:else}
      <section class="pane" aria-label={repository.repository}>
        <h2 class="name">{repository.repository}</h2>
        <p class="facts">
          {[repository.baseModel === null || repository.baseModel === undefined ? null : `Base model ${repository.baseModel}`, repository.licence, repository.formats.join(', ')]
            .filter((part) => part !== null && part !== undefined && part !== '')
            .join(' · ')}
        </p>
        {#if repository.approved}
          <FormButton tone="primary" size="sm" icon="carbon:add" busy={store.adding} onclick={() => void add(repository.repository)}>Add to library</FormButton>
          <p class="note">The hub reads the files of the repository. Then its variants and where each one fits show here.</p>
        {:else if confirming}
          <p class="warning" role="alert">{repository.organisation} is not a trusted organisation. No one checked its files, and a model file can harm the machine that loads it. Add it only if you trust {repository.organisation}.</p>
          <div class="actions">
            <FormButton tone="danger" size="sm" icon="carbon:warning" busy={store.adding} onclick={() => void add(repository.repository, true)}>Add anyway</FormButton>
            <FormButton size="sm" onclick={() => { confirming = false; }}>Cancel</FormButton>
          </div>
        {:else}
          <FormButton size="sm" icon="carbon:add" onclick={() => { confirming = true; }}>Add to library</FormButton>
          <p class="note">{repository.organisation} is not a trusted organisation. You confirm before the hub reads its files.</p>
        {/if}
        {#if store.refusal !== ''}<p class="refusal" role="alert">{store.refusal}</p>{/if}
      </section>
    {/if}
  {/if}
  <section class="pane setting" aria-labelledby="community-search">
    <span id="community-search" class="label">Community search</span>
    <Switch checked={store.settings.community} labelledby="community-search" describedby="community-note" onchange={(next) => { void store.setCommunity(next); }} />
    <p id="community-note" class="note">Searches each owner on Hugging Face, not only the trusted organisations. Your search words go to Hugging Face. On by default; only a person can change it.</p>
  </section>
</div>

<style>
  .column {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    min-inline-size: 0;
  }

  .pane {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    align-items: start;
    padding: var(--space-4);
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
  }

  .setting {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
  }

  .setting .note {
    grid-column: 1 / -1;
  }

  .name {
    margin: 0;
    overflow-wrap: anywhere;
    font-family: var(--font-mono);
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
  }

  .label {
    font-weight: var(--weight-medium);
  }

  .facts,
  .note {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .actions {
    display: flex;
    gap: var(--space-2);
  }

  .warning {
    margin: 0;
    color: var(--status-warning-text);
    font-size: var(--text-sm);
  }

  .refusal {
    margin: 0;
    color: var(--status-down-text);
    font-size: var(--text-sm);
  }
</style>
