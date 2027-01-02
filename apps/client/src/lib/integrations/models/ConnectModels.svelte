<script lang="ts">
  import { untrack } from 'svelte';
  import ActionLink from '$lib/forms/ActionLink.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import type { ModelProviders } from './providers.svelte';
  import { type ModelService, nameFor } from './services';

  const { providers, service }: { providers: ModelProviders; service: ModelService } = $props();
  const asks = untrack(() => (typeof service.place === 'string' ? undefined : service.place));
  let typed = $state('');
  // Only in memory, and gone when the hub has it (LOG-007).
  let key = $state('');
  let busy = $state(false);
  let failure = $state('');
  const place = $derived(typeof service.place === 'string' ? service.place : typed.trim());
  const complete = $derived(key.trim() !== '' && (asks === undefined || place !== ''));

  async function connect(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (busy || !complete) return;
    busy = true;
    failure = '';
    const name = nameFor(service, place, providers.list?.map((each) => each.name) ?? []);
    const answer = await providers.api.connect({ name, kind: service.kind, place, key: key.trim(), agreed: true });
    if (answer.ok) {
      key = '';
      await providers.load();
    } else failure = answer.error.message;
    busy = false;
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
  {#if failure !== ''}<p class="failure" role="alert">{failure}</p>{/if}
  <!-- The button is the agreement (MGW-022), so the words stand beside it. -->
  <div class="submit">
    <p>Prompts for these models go through your hub to {service.key === 'other' ? 'this provider' : service.name}, which bills you.</p>
    <FormButton type="submit" tone="primary" {busy} aria-disabled={!complete}>Agree and connect</FormButton>
  </div>
</form>

<style>
  form {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-4);
  }

  .submit {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding-block-start: var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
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
