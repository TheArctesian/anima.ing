<script lang="ts">
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import { Sending } from '$lib/forms/sending.svelte';
  import SubmitBar from '$lib/forms/SubmitBar.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import { afterSuccess, type HubResult } from '$lib/hub/hub';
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
  const sending = new Sending();
  const complete = $derived(baseUrl.trim() !== '' && apiKey.trim() !== '');

  function connect(event: SubmitEvent): void {
    event.preventDefault();
    if (sending.busy || !complete) return;
    const input = { label: labelFor({ label, baseUrl }, accounts), baseUrl: baseUrl.trim().replace(/\/+$/, ''), apiKey: apiKey.trim() };
    apiKey = '';
    void sending.run(() => afterSuccess(onConnect(input), () => {
      label = '';
      baseUrl = '';
    }));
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
  {#if sending.failure !== ''}<p role="alert">{sending.failure}</p>{/if}
  <SubmitBar busy={sending.busy} {complete} action="Connect">
    <span><Icon name="carbon:locked" size="sm" />Your key is encrypted and never shown again.</span>
  </SubmitBar>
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

  span {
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
