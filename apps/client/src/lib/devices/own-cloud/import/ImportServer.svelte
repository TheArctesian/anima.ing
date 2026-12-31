<script lang="ts">
  import { untrack } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import type { HubError } from '$lib/hub/hub';
  import type { Account, CloudApi, FoundServer, Install } from '../api';
  import InstallCommand from './InstallCommand.svelte';
  import { nameProblem, powerOf } from '../offer';

  interface Props {
    api: Pick<CloudApi, 'found' | 'import'>;
    accounts: readonly Account[];
    ondone: () => void;
    oncancel: () => void;
  }

  const { api, accounts, ondone, oncancel }: Props = $props();
  let account = $state(untrack(() => accounts[0]?.id ?? ''));
  let found = $state.raw<readonly FoundServer[] | null>(null);
  let chosen = $state.raw<FoundServer | null>(null);
  let name = $state('');
  let wrongName = $state<string | null>(null);
  let problem = $state<HubError | null>(null);
  let busy = $state(false);
  let install = $state.raw<Install | null>(null);

  async function load(id: string): Promise<void> {
    found = null;
    chosen = null;
    problem = null;
    const answer = await api.found(id);
    if (id !== account) return;
    if (answer.ok) found = answer.value;
    else problem = answer.error;
  }

  function choose(server: FoundServer | null): void {
    chosen = server;
    name = server?.suggestedName ?? '';
    wrongName = null;
    problem = null;
  }

  async function add(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (busy || chosen === null) return;
    wrongName = nameProblem(name.trim());
    if (wrongName !== null) return;
    busy = true;
    problem = null;
    const answer = await api.import({ account, server: chosen.id, name: name.trim() });
    busy = false;
    if (!answer.ok) problem = answer.error;
    else if (answer.value === null) ondone();
    else install = answer.value;
  }

  $effect(() => { void load(account); });
</script>

{#if install !== null}
  <InstallCommand {install} server={chosen?.name ?? name} {ondone} />
{:else if chosen !== null}
  <form onsubmit={add} novalidate>
    <p>
      {#if chosen.device == null}Anima shows a command that you run on {chosen.name}. Nothing at the provider changes.
      {:else}{chosen.name} is in Devices as {chosen.device.name}, so nothing is installed.{/if}
      After the import you can delete the server from here. An agent cannot.
    </p>
    <Field label="Name in Anima" error={wrongName ?? undefined}>
      {#snippet children(link)}<Input {...link} autocomplete="off" autocapitalize="off" spellcheck="false" bind:value={name} />{/snippet}
    </Field>
    {#if problem !== null}<p role="alert">{problem.message}</p>{/if}
    <div class="actions">
      <FormButton aria-disabled={busy} onclick={() => { if (!busy) choose(null); }}>Back</FormButton>
      <FormButton type="submit" tone="primary" {busy}>Import server</FormButton>
    </div>
  </form>
{:else}
  <div class="found">
    {#if accounts.length > 1}
      <Field label="Account">
        {#snippet children(link)}
          <Select {...link} bind:value={account}>
            {#each accounts as one (one.id)}<option value={one.id}>{one.label}</option>{/each}
          </Select>
        {/snippet}
      </Field>
    {/if}
    {#if problem !== null}
      <p role="alert">{problem.message}</p>
    {:else if found === null}
      <p role="status">Reading the servers of the account…</p>
    {:else if found.length === 0}
      <p>Each server of this account is in Anima already.</p>
    {:else}
      <ul>
        {#each found as server (server.id)}
          <li>
            <div>
              <b>{server.name}</b>
              <p>{server.type}, {server.location}, {powerOf(server)}</p>
              {#if server.device != null}<p>In Devices as {server.device.name}</p>{/if}
            </div>
            <FormButton size="sm" aria-label="Import {server.name}" onclick={() => { choose(server); }}>Import</FormButton>
          </li>
        {/each}
      </ul>
    {/if}
    <div class="actions">
      <FormButton onclick={oncancel}>Back</FormButton>
      {#if problem !== null}<FormButton onclick={() => void load(account)}>Try again</FormButton>{/if}
    </div>
  </div>
{/if}

<style>
  .found,
  form,
  ul {
    display: grid;
    gap: var(--space-3);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    gap: var(--space-2);
    justify-items: start;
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
