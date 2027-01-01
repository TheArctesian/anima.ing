<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import type { HubResult } from '$lib/hub/hub';
  import { isKeyOf } from './account';

  interface Props {
    program: string;
    vendor: string;
    /** Sends the key to the hub, once for each press or paste. */
    onsave: (key: string) => Promise<HubResult<unknown>>;
    oncancel?: () => void;
  }

  const { program, vendor, onsave, oncancel }: Props = $props();
  // Only in memory, and gone when the hub has it (LOG-007).
  let key = $state('');
  let busy = $state(false);
  let failure = $state('');
  const complete = $derived(key.trim() !== '');

  function received(event: Event): void {
    failure = '';
    if (event instanceof InputEvent && event.inputType === 'insertFromPaste' && isKeyOf(program, key)) void save();
  }

  async function save(event?: SubmitEvent): Promise<void> {
    event?.preventDefault();
    if (busy || !complete) return;
    busy = true;
    const answer = await onsave(key.trim());
    busy = false;
    if (answer.ok) key = '';
    else failure = answer.error.message;
  }

  /** It opened from a menu that is gone, so the focus comes here. */
  const focus = (form: HTMLFormElement): void => { if (oncancel !== undefined) form.querySelector('input')?.focus(); };
</script>

<!-- A key as an account of the hub (THR-344). No `name` attributes: a form that the browser submits would put its fields in the URL (F-8). -->
<form onsubmit={save} novalidate autocomplete="off" {@attach focus}>
  <Field label="API key" constraint="{vendor} bills each request. The agent can read this key while it runs, so use one with a spending limit." error={failure}>
    {#snippet children(link)}<Input {...link} type="password" autocomplete="off" autocapitalize="off" spellcheck="false" bind:value={key} oninput={received} />{/snippet}
  </Field>
  <div>
    <FormButton size="sm" type="submit" {busy} aria-disabled={!complete}>Save the key</FormButton>
    {#if oncancel !== undefined}<FormButton size="sm" tone="ghost" onclick={oncancel}>Cancel</FormButton>{/if}
  </div>
</form>

<style>
  form {
    display: grid;
    gap: var(--space-3);
  }

  div {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>
