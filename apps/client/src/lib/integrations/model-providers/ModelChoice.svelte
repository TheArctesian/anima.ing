<script lang="ts">
  import { untrack } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import type { HubResult } from '$lib/hub/hub';
  import type { ModelProvider } from './known';
  import type { ModelProviders } from './providers.svelte';

  interface Props {
    providers: ModelProviders;
    provider: ModelProvider;
    onsave: (models: readonly string[]) => Promise<HubResult<unknown>>;
    oncancel?: (() => void) | undefined;
    /** How long a search waits for the next letter: the hub asks the provider each time. */
    wait?: number;
  }

  const { providers, provider, onsave, oncancel, wait = 350 }: Props = $props();
  const uid = $props.id();
  let query = $state('');
  let found = $state.raw<readonly string[] | null>(null);
  let chosen = $state.raw<readonly string[]>(untrack(() => provider.models));
  let note = $state('');
  let busy = $state(false);
  let failure = $state('');
  const words = $derived(query.trim());
  /** The chosen ones stay in view first, so that a new search does not hide them. */
  const shown = $derived([...chosen, ...(found ?? []).filter((model) => !chosen.includes(model))]);
  const typed = $derived(words !== '' && !/\s/.test(words) && found !== null && !shown.includes(words) ? words : undefined);

  $effect(() => {
    const search = words;
    let current = true;
    const timer = setTimeout(async () => {
      const answer = await providers.catalogue(provider.name, search);
      if (!current) return;
      found = answer.ok ? answer.value : [];
      note = answer.ok ? '' : answer.error.message;
    }, search === '' ? 0 : wait);
    return () => {
      current = false;
      clearTimeout(timer);
    };
  });

  function toggle(model: string, on: boolean): void {
    chosen = on ? [...chosen, model] : chosen.filter((each) => each !== model);
  }

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (busy) return;
    busy = true;
    const answer = await onsave(chosen);
    busy = false;
    failure = answer.ok ? '' : answer.error.message;
  }
</script>

<form onsubmit={save} novalidate autocomplete="off">
  <Input type="search" icon="carbon:search" aria-label="Search the models of {provider.name}" placeholder="Search or type a model" autocapitalize="off" spellcheck="false" bind:value={query} />
  {#if note !== ''}<p role="status">{note}</p>{/if}
  <ul aria-label="Models" aria-busy={found === null}>
    {#each shown as model, index (model)}
      <li><input type="checkbox" id="{uid}-{index}" checked={chosen.includes(model)} onchange={(event) => { toggle(model, event.currentTarget.checked); }} /><label for="{uid}-{index}">{model}</label></li>
    {:else}
      {#if typed === undefined && note === ''}<li role="status">{found === null ? 'Reading the models…' : 'No model has this name.'}</li>{/if}
    {/each}
    {#if typed !== undefined}
      <li><FormButton size="sm" reflow icon="carbon:add" onclick={() => { toggle(typed, true); query = ''; }}>Add {typed}</FormButton></li>
    {/if}
  </ul>
  {#if failure !== ''}<p class="failure" role="alert">{failure}</p>{/if}
  <div class="actions">
    <FormButton type="submit" tone="primary" size="sm" {busy}>Save {chosen.length === 0 ? 'no models' : chosen.length === 1 ? '1 model' : `${String(chosen.length)} models`}</FormButton>
    {#if oncancel !== undefined}<FormButton tone="ghost" size="sm" onclick={oncancel}>Cancel</FormButton>{/if}
  </div>
</form>

<style>
  form {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-3);
  }

  ul {
    display: grid;
    align-content: start;
    max-block-size: calc(var(--space-16) * 4);
    margin: 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-block-size: var(--control-md);
    color: var(--text-secondary);
  }

  label {
    flex: 1;
    min-inline-size: 0;
    padding-block: var(--space-1);
    color: var(--text);
    overflow-wrap: anywhere;
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .failure {
    color: var(--status-down-text);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  @media (pointer: coarse) {
    li { min-block-size: var(--target-min-touch); }
  }
</style>
