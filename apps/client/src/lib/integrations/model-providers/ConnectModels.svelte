<script lang="ts">
  import { untrack } from 'svelte';
  import ActionLink from '$lib/forms/ActionLink.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import { Sending } from '$lib/forms/sending.svelte';
  import SubmitBar from '$lib/forms/SubmitBar.svelte';
  import { afterSuccess } from '$lib/hub/hub';
  import type { ModelProviders } from './providers.svelte';
  import { type KnownProvider, nameFor } from './known';

  const { providers, service }: { providers: ModelProviders; service: KnownProvider } = $props();
  const asks = untrack(() => (typeof service.place === 'string' ? undefined : service.place));
  let typed = $state('');
  // Only in memory, and gone when the hub has it (LOG-007).
  let key = $state('');
  const sending = new Sending();
  const place = $derived(typeof service.place === 'string' ? service.place : typed.trim());
  const complete = $derived(key.trim() !== '' && (asks === undefined || place !== ''));

  function connect(event: SubmitEvent): void {
    event.preventDefault();
    if (!complete) return;
    const name = nameFor(service, place, providers.list?.map((each) => each.name) ?? []);
    void sending.run(() => afterSuccess(providers.connect({ name, kind: service.kind, place, key: key.trim(), agreed: true }), async () => {
      key = '';
      await providers.load();
    }));
  }
</script>

<!-- No `name` attributes: a form that the browser submits would put its fields in the URL (F-8). -->
<form onsubmit={connect} novalidate autocomplete="off">
  {#if service.page !== undefined}<div><ActionLink icon="carbon:launch" href={service.page} target="_blank" rel="noopener noreferrer">Get a key</ActionLink></div>{/if}
  {#if asks !== undefined}
    <Field fill label={asks.label} {...asks.constraint === undefined ? {} : { constraint: asks.constraint }}>
      {#snippet children(link)}<Input {...link} placeholder={asks.placeholder} autocomplete="off" autocapitalize="off" spellcheck="false" bind:value={typed} />{/snippet}
    </Field>
  {/if}
  <Field fill label="API key" constraint="Encrypted on your hub and never shown again.">
    {#snippet children(link)}<Input {...link} type="password" autocomplete="off" autocapitalize="off" spellcheck="false" bind:value={key} />{/snippet}
  </Field>
  {#if sending.failure !== ''}<p class="failure" role="alert">{sending.failure}</p>{/if}
  <!-- The button is the agreement (MGW-022), so the words stand beside it. -->
  <SubmitBar busy={sending.busy} {complete} action="Agree and connect" wrap>
    <p>Prompts for these models go through your hub to {service.key === 'other' ? 'this provider' : service.name}, which bills you.</p>
  </SubmitBar>
</form>

<style>
  form {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-4);
  }

  p {
    flex: 1 1 calc(var(--space-16) * 3);
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .failure {
    color: var(--status-down-text);
  }
</style>
