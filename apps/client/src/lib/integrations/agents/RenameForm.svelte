<script lang="ts">
  import { untrack } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import type { HubResult } from '$lib/hub/hub';
  import { type AgentAccount, labelFault } from './account';

  interface Props {
    account: AgentAccount;
    others: readonly AgentAccount[];
    onsave: (label: string) => Promise<HubResult<unknown>>;
    oncancel: () => void;
  }

  const { account, others, onsave, oncancel }: Props = $props();
  let label = $state(untrack(() => account.label));
  let busy = $state(false);
  let failure = $state('');

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (busy) return;
    failure = labelFault(label, others) ?? '';
    if (failure !== '') return;
    busy = true;
    const answer = await onsave(label.trim());
    busy = false;
    if (!answer.ok) failure = answer.error.message;
  }

  const focus = (form: HTMLFormElement): void => { form.querySelector('input')?.select(); };
</script>

<form onsubmit={save} novalidate autocomplete="off" {@attach focus}>
  <Field label="Name of the account" error={failure}>
    {#snippet children(link)}<Input {...link} autocomplete="off" bind:value={label} oninput={() => { failure = ''; }} />{/snippet}
  </Field>
  <div>
    <FormButton size="sm" type="submit" tone="primary" {busy}>Save</FormButton>
    <FormButton size="sm" tone="ghost" onclick={oncancel}>Cancel</FormButton>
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
