<script lang="ts">
  import { onDestroy } from 'svelte';
  import { isProviderKey, type ProviderKey } from '$lib/agent-threads/live/wire/sign-in';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import { KEYS } from './ways';

  interface Props {
    /** Takes the key one time. */
    onsave: (way: ProviderKey, key: string) => void;
    onback: () => void;
  }

  const { onsave, onback }: Props = $props();
  const id = $props.id();
  let way = $state<ProviderKey>('anthropic_key');
  // Only in memory, and gone at the save or when the person leaves (LOG-007).
  let key = $state('');
  let failure = $state('');
  const provider = $derived(KEYS.find((each) => each.with === way)?.name ?? '');

  function save(event: SubmitEvent): void {
    event.preventDefault();
    const typed = key.trim();
    if (!isProviderKey(typed)) {
      failure = typed === '' ? 'Paste the key first.' : 'That is not an API key. Copy the whole key again.';
      return;
    }
    key = '';
    onsave(way, typed);
  }

  onDestroy(() => { key = ''; });
  const focus = (form: HTMLFormElement): void => { form.querySelector<HTMLInputElement>('input[type="password"]')?.focus({ preventScroll: true }); };
</script>

<!-- No `name` on the key: a form that the browser submits would put its fields in the URL (F-8). -->
<form onsubmit={save} novalidate autocomplete="off" {@attach focus}>
  <fieldset>
    <legend>Provider</legend>
    <div class="rows">
      {#each KEYS as each (each.with)}
        <label><input type="radio" name="{id}-provider" value={each.with} bind:group={way} /> {each.name}</label>
      {/each}
    </div>
  </fieldset>
  <Field label="API key" constraint="Anima gives it to OpenCode one time and keeps no copy. {provider} bills each request." error={failure}>
    {#snippet children(link)}<Input {...link} type="password" autocomplete="off" autocapitalize="off" spellcheck="false" bind:value={key} oninput={() => { failure = ''; }} />{/snippet}
  </Field>
  <div class="acts">
    <FormButton tone="primary" type="submit">Save in OpenCode</FormButton>
    <FormButton tone="ghost" onclick={onback}>Back</FormButton>
  </div>
</form>

<style>
  form {
    display: grid;
    gap: var(--space-3);
  }

  fieldset {
    min-inline-size: 0;
    margin: 0;
    padding: 0;
    border: 0;
  }

  .rows {
    display: grid;
    border-radius: var(--radius-control);
    background: var(--surface-base);
    overflow: hidden;
  }

  legend {
    padding: 0 0 var(--space-2);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  label {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-block-size: var(--control-md);
    padding-inline: var(--space-3);
    cursor: pointer;
  }

  label + label {
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  label:hover {
    background: var(--surface-hover);
  }

  input[type='radio'] {
    inline-size: var(--icon-sm);
    block-size: var(--icon-sm);
    margin: 0;
    accent-color: var(--accent);
  }

  form :global(input[type='password']) {
    inline-size: 100%;
  }

  .acts {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  @media (pointer: coarse) {
    label { min-block-size: var(--target-min-touch); }
  }
</style>
