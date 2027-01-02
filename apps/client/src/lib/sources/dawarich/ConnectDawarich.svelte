<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Icon from '$lib/icons/Icon.svelte';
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
  <Field fill label="Address">
    {#snippet children(link)}<Input {...link} type="url" placeholder="https://dawarich.example.com" autocomplete="off" autocapitalize="off" spellcheck="false" bind:value={baseUrl} />{/snippet}
  </Field>
  <div class="credentials">
    <Field fill label="API key" constraint="From your Dawarich account settings.">
      {#snippet children(link)}<Input {...link} type="password" autocomplete="off" autocapitalize="off" spellcheck="false" bind:value={apiKey} />{/snippet}
    </Field>
    <Field fill label="Name (optional)">
      {#snippet children(link)}<Input {...link} maxlength={64} placeholder="Dawarich" bind:value={label} />{/snippet}
    </Field>
  </div>
  {#if failure !== ''}<p role="alert">{failure}</p>{/if}
  <div class="submit">
    <span><Icon name="carbon:locked" size="sm" />Your key is encrypted and never shown again.</span>
    <FormButton type="submit" tone="primary" {busy} aria-disabled={!complete}>Connect</FormButton>
  </div>
</form>

<style>
  form {
    container-type: inline-size;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-4);
  }

  .credentials {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    align-items: start;
    gap: var(--space-4);
  }

  @container (min-width: 26rem) {
    .credentials {
      grid-template-columns: minmax(0, 3fr) minmax(0, 2fr);
    }
  }

  .submit {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding-block-start: var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  .submit span {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: var(--space-2);
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  p {
    margin: 0;
    color: var(--status-down-text);
    font-size: var(--text-sm);
  }
</style>
