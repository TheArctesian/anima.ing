<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import type { ReadingAccounts } from './reading.svelte';
  import { isFeedOf, type Route, routesOf } from './providers';

  const { reading, service }: { reading: ReadingAccounts; service: string } = $props();
  let picked = $state<Route | null>(null);
  let value = $state('');
  let failure = $state('');
  const routes = $derived(routesOf(service));
  const route = $derived(picked ?? routes[0]);
  const complete = $derived(route === 'browser' || value.trim() !== '');
  /** The service gives the name; a second account gets its number, so the person types none. */
  const label = $derived.by(() => {
    const taken = new Set(reading.list?.filter((account) => account.provider === service).map((account) => account.label));
    let name = service;
    for (let number = 2; taken.has(name); number += 1) name = `${service} ${String(number)}`;
    return name;
  });
  const WORDS: Readonly<Record<Route, string>> = { feed: 'RSS feed', approval: 'Approval', browser: 'Local browser' };

  function received(event: Event): void {
    if (event instanceof InputEvent && event.inputType === 'insertFromPaste' && isFeedOf(service, value)) void connect();
  }

  async function connect(event?: SubmitEvent): Promise<void> {
    event?.preventDefault();
    if (reading.busy || !complete) return;
    failure = '';
    const named = { provider: service, label };
    const answer = await reading.manage(route === 'browser' ? { action: 'browser', ...named } : { action: 'connect', ...named, value: value.trim() });
    if (answer.ok) value = '';
    else failure = answer.error.message;
  }
</script>

<!-- No `name` attributes: a form that the browser submits would put its fields in the URL (F-8). -->
<form onsubmit={connect} novalidate autocomplete="off">
  {#if routes.length > 1}
    <Field label="Connection">
      {#snippet children(link)}
        <Select {...link} value={route} onchange={(event) => { picked = event.currentTarget.value as Route; value = ''; }}>
          {#each routes as each (each)}<option value={each}>{WORDS[each]}</option>{/each}
        </Select>
      {/snippet}
    </Field>
  {/if}
  {#if route === 'feed'}
    <Field label="{service} RSS feed URL" constraint="The hub keeps the address encrypted and reads it every six hours.">
      {#snippet children(link)}<Input {...link} type="password" autocomplete="off" autocapitalize="off" spellcheck="false" bind:value oninput={received} />{/snippet}
    </Field>
  {:else if route === 'approval'}
    <Field label="Public OAuth client ID" constraint="From your application at {service}. You then get a code to enter there.">
      {#snippet children(link)}<Input {...link} autocomplete="off" autocapitalize="off" spellcheck="false" bind:value />{/snippet}
    </Field>
  {:else}
    <p>Experimental. It needs the companion on your computer and a sign-in there. Check the number of records before you send them to your hub.</p>
    {#if service === 'Audible'}<p>Use Audible US in a browser of its own, or a named profile of the unofficial audible-cli.</p>{/if}
  {/if}
  {#if failure !== ''}<p class="fault" role="alert">{failure}</p>{/if}
  <div>
    <FormButton type="submit" tone="primary" busy={reading.busy} aria-disabled={!complete}>
      {route === 'browser' ? 'Set up local sync' : route === 'approval' ? `Sign in with ${service}` : 'Connect feed'}
    </FormButton>
  </div>
</form>

<style>
  form {
    display: grid;
    gap: var(--space-3);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .fault {
    color: var(--status-down-text);
  }
</style>
