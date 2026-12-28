<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import type { HubResult } from '$lib/hub/hub';
  import type { DawarichInput, SourceAccount } from '../api';
  import { labelFor } from './label';

  interface Props {
    /** The Dawarich accounts that the hub has: a new key for one of them keeps its name. */
    accounts: readonly SourceAccount[];
    /** The form keeps no copy of the key that it passes (R-261). */
    onConnect: (input: DawarichInput) => Promise<HubResult<unknown>>;
  }

  const { accounts, onConnect }: Props = $props();
  let label = $state('');
  let baseUrl = $state('');
  let apiKey = $state('');
  let busy = $state(false);
  let failure = $state('');
  const complete = $derived(baseUrl.trim() !== '' && apiKey.trim() !== '');

  async function connect(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (busy || !complete) return;
    const input = { label: labelFor({ label, baseUrl }, accounts), baseUrl: baseUrl.trim().replace(/\/+$/, ''), apiKey: apiKey.trim() };
    busy = true;
    failure = '';
    apiKey = '';
    const answer = await onConnect(input);
    busy = false;
    if (answer.ok) {
      label = '';
      baseUrl = '';
    } else failure = answer.error.message;
  }
</script>

<!-- No `name` attributes: a form that the browser submits would put its fields in the URL (F-8). -->
<form onsubmit={connect} novalidate autocomplete="off">
  <Field label="Address" constraint="The address of your own Dawarich, for example https://dawarich.example.com.">
    {#snippet children(link)}<Input {...link} type="url" autocomplete="off" autocapitalize="off" spellcheck="false" bind:value={baseUrl} />{/snippet}
  </Field>
  <Field label="API key" constraint="In Dawarich, open your account settings. The hub keeps the key encrypted and never shows it again.">
    {#snippet children(link)}<Input {...link} type="password" autocomplete="off" autocapitalize="off" spellcheck="false" bind:value={apiKey} />{/snippet}
  </Field>
  <Field label="Name (optional)">
    {#snippet children(link)}<Input {...link} maxlength={64} placeholder="Dawarich" bind:value={label} />{/snippet}
  </Field>
  {#if failure !== ''}<p role="alert">{failure}</p>{/if}
  <div><FormButton type="submit" tone="primary" {busy} aria-disabled={!complete}>Connect</FormButton></div>
</form>

<style>
  form {
    display: grid;
    gap: var(--space-3);
  }

  p {
    margin: 0;
    color: var(--status-down-text);
    font-size: var(--text-sm);
  }
</style>
