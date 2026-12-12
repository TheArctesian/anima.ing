<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import ModelDetail from '$lib/model-library/ModelDetail.svelte';
  import type { LibraryStore } from '$lib/model-library/store.svelte';
  import { shortCount, type HubStore } from './store.svelte';

  /**
   * The selected repository of Hugging Face (Frame 16 of the hosting mockup). In the library: its variants with the fit of
   * each on the machines and Pull (the Library's own detail; FIT-005, PULL-001). Not in the library: Add to library
   * (LIBM-004). A repository of an organisation that is not trusted asks the person to confirm first, as its files come
   * from an owner that no one checked (SEC-C-009).
   */
  const { store, library }: { store: HubStore; library: LibraryStore } = $props();
  const repository = $derived(store.repository);
  const created = $derived(repository?.createdAt == null ? null : new Date(repository.createdAt).toLocaleDateString(
    undefined, { dateStyle: 'medium', timeZone: 'UTC' },
  ));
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

{#if repository !== undefined}
  <section class="pane" aria-label={repository.repository}>
    <div class="header">
      <h2 class="name">{repository.repository}</h2>
      <span class={['trust', repository.approved && 'approved']}>{repository.approved ? 'Approved publisher' : 'Unapproved publisher'}</span>
    </div>
    <dl>
      <div><dt>Formats</dt><dd>{repository.formats.join(', ')}</dd></div>
      <div><dt>Activity</dt><dd>{shortCount(repository.downloads)} downloads · {shortCount(repository.likes)} likes</dd></div>
      {#if repository.baseModel !== null && repository.baseModel !== undefined}<div><dt>Base model</dt><dd>{repository.baseModel}</dd></div>{/if}
      {#if repository.licence !== null && repository.licence !== undefined}<div><dt>Licence</dt><dd>{repository.licence}</dd></div>{/if}
      {#if repository.task !== null && repository.task !== undefined}<div><dt>Task</dt><dd>{repository.task}</dd></div>{/if}
      {#if created !== null}<div><dt>Repository created</dt><dd>{created}</dd></div>{/if}
    </dl>
    {#if model === null}
      {#if repository.approved}
        <FormButton tone="primary" size="sm" icon="carbon:add" busy={store.adding} onclick={() => void add(repository.repository)}>Add to library</FormButton>
        <p class="note">The hub reads the repository files and saves variants in the library for later download.</p>
      {:else if confirming}
        <p class="warning" role="alert">Anima has not approved {repository.organisation}. An untrusted model file can harm the machine that loads it. Continue only if you trust this publisher.</p>
        <div class="actions">
          <FormButton tone="danger" size="sm" icon="carbon:warning" busy={store.adding} onclick={() => void add(repository.repository, true)}>Add anyway</FormButton>
          <FormButton size="sm" onclick={() => { confirming = false; }}>Cancel</FormButton>
        </div>
      {:else}
        <FormButton size="sm" icon="carbon:add" onclick={() => { confirming = true; }}>Add to library</FormButton>
        <p class="note">Review the publisher before adding its models.</p>
      {/if}
    {/if}
    {#if store.refusal !== ''}<p class="refusal" role="alert">{store.refusal}</p>{/if}
  </section>
  {#if libraryModel !== undefined}<ModelDetail store={library} model={libraryModel} />{/if}
{/if}

<style>
  .pane {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    align-items: start;
    padding: var(--space-4);
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
  }

  .header {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    align-items: baseline;
  }

  .trust {
    padding-inline: var(--space-2);
    border-radius: var(--radius-sm);
    background: var(--status-warning-tint);
    color: var(--status-warning-text);
    font-size: var(--text-xs);
  }

  .trust.approved {
    background: var(--status-up-tint);
    color: var(--status-up-text);
  }

  dl {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 9rem), 1fr));
    gap: var(--space-3);
    inline-size: 100%;
    margin-block: var(--space-2);
    font-size: var(--text-sm);
  }

  dt {
    color: var(--text-secondary);
  }

  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .name {
    margin: 0;
    overflow-wrap: anywhere;
    font-family: var(--font-mono);
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
  }

  .note {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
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
