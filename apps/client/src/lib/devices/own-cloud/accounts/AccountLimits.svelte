<script lang="ts">
  import { untrack } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import type { HubError } from '$lib/hub/hub';
  import type { Account, CloudApi } from '../api';

  interface Props {
    account: Account;
    api: Pick<CloudApi, 'limit'>;
    ondone: () => void;
    oncancel: () => void;
  }

  const { account, api, ondone, oncancel }: Props = $props();
  let monthly = $state<number | null | undefined>(untrack(() => account.monthlyLimit));
  let servers = $state<number | null | undefined>(untrack(() => account.mostServers));
  let busy = $state(false);
  let problem = $state<HubError | null>(null);
  let wrong = $state.raw<readonly string[]>([]);

  /** The browser gives no value for a text that is not a number, and no value is no limit. */
  function notNumbers(form: HTMLFormElement): string[] {
    return ['monthly', 'servers'].filter((name) => {
      const field = form.elements.namedItem(name);
      return field instanceof HTMLInputElement && field.validity.badInput;
    });
  }

  const errorOf = (name: string): string | undefined => (wrong.includes(name) ? 'Give a number, or leave it empty for no limit.' : undefined);

  async function save(event: SubmitEvent & { currentTarget: HTMLFormElement }): Promise<void> {
    event.preventDefault();
    if (busy) return;
    wrong = notNumbers(event.currentTarget);
    if (wrong.length > 0) return;
    busy = true;
    problem = null;
    const answer = await api.limit(account.id, { monthly: monthly ?? null, servers: servers ?? null });
    busy = false;
    if (answer.ok) ondone();
    else problem = answer.error;
  }
</script>

<form onsubmit={save} novalidate>
  <div class="amounts">
    <Field label={account.currency === '' ? 'Most a month' : `Most a month (${account.currency})`} error={errorOf('monthly')}>
      {#snippet children(link)}<Input {...link} name="monthly" type="number" min={0} step="any" placeholder="No limit" bind:value={monthly} />{/snippet}
    </Field>
    <Field label="Most servers" error={errorOf('servers')}>
      {#snippet children(link)}<Input {...link} name="servers" type="number" min={1} step={1} placeholder="No limit" bind:value={servers} />{/snippet}
    </Field>
  </div>
  <p>Anima makes no server that passes a limit, also when an agent asks. The month is the price of the servers that Anima made, before tax. Traffic, addresses and extra disks are not in it, and servers that are there stay.</p>
  {#if problem !== null}<p role="alert">{problem.message}</p>{/if}
  <div class="actions">
    <FormButton aria-disabled={busy} onclick={oncancel}>Cancel</FormButton>
    <FormButton icon="carbon:checkmark" type="submit" tone="primary" {busy}>Save limits</FormButton>
  </div>
</form>

<style>
  form {
    display: grid;
    gap: var(--space-2);
  }

  .amounts {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-2);
  }

  .actions {
    display: flex;
    gap: var(--space-2);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  [role='alert'] {
    color: var(--status-down);
  }
</style>
