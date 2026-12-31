<script lang="ts">
  import Field from '$lib/forms/field/Field.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import type { DnsProvider } from '../api';
  import type { DomainsStore } from '../store.svelte';

  /** The token stays in this field until it is sent, and the field is empty after that (LOG-007). */
  const { dns, provider, replaces, ondone, onclose }: { dns: DomainsStore; provider: DnsProvider; replaces: string | null; ondone: () => void; onclose: () => void } = $props();
  let token = $state('');
  let problem = $state('');
  let sending = $state(false);

  async function connect(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (sending) return;
    if (token.trim() === '') {
      problem = 'Paste the token first.';
      return;
    }
    const opened = dns.dialog;
    const { key, name } = provider;
    sending = true;
    problem = '';
    const answer = dns.connect({ provider: key, token: token.trim(), replaces });
    token = '';
    const result = await answer;
    sending = false;
    if (!result.ok) {
      problem = result.error.message;
      if (dns.dialog !== opened) dns.note = problem;
      return;
    }
    dns.note = `${name} is connected.`;
    if (dns.dialog === opened) ondone();
  }
</script>

<form onsubmit={(event) => void connect(event)} novalidate>
  <div class="step">
    <b>Make a token</b>
    <p>The link fills in rights to change all your domains and their DNS, settings, certificates, page rules, firewall and cache, and to read their analytics. Anima uses only DNS today, and cannot see which rights a token has. Make the token there, and copy it.</p>
    <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the page of the provider that makes a token -->
    <a href={provider.tokenLink} target="_blank" rel="noopener noreferrer" data-autofocus>Open {provider.name}</a>
  </div>
  <Field label="Paste the token" constraint="The hub keeps it sealed. No screen, command or log shows it again." error={problem}>
    {#snippet children(link)}<Input {...link} type="password" mono autocomplete="off" spellcheck="false" bind:value={token} disabled={sending} />{/snippet}
  </Field>
  <div class="ends">
    <FormButton onclick={onclose} disabled={sending}>Cancel</FormButton>
    <FormButton type="submit" tone="primary" busy={sending}>Show my domains</FormButton>
  </div>
</form>

<style>
  form, .step { display: grid; gap: var(--space-4); }
  .step { gap: var(--space-2); justify-items: start; }
  p { margin: 0; color: var(--text-secondary); font-size: var(--text-sm); }
  b { font-size: var(--text-sm); font-weight: var(--weight-medium); }
  form :global(input) { inline-size: 100%; }

  a {
    display: inline-flex;
    align-items: center;
    min-block-size: var(--control-md);
    padding-inline: var(--space-3);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-control);
    background: var(--surface-raised);
    color: var(--text);
    text-decoration: none;
  }

  a:hover { background: var(--surface-hover); }
  a:focus-visible { outline: var(--border-focus) solid var(--focus-ring); outline-offset: var(--border-focus); }
  .ends { display: flex; flex-wrap: wrap; justify-content: space-between; gap: var(--space-2); }
</style>
