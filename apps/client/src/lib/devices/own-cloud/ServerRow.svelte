<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import type { HubError } from '$lib/hub/hub';
  import type { CloudApi, Server } from './api';
  import { endOf, KEEP, type Ending } from './ending';
  import EndingField from './EndingField.svelte';
  import { stateOf } from './offer';

  interface Props {
    server: Server;
    api: Pick<CloudApi, 'delete' | 'end'>;
    ondeleted: () => void;
    /** When it goes by itself changed. */
    onended: () => void;
  }

  const { server, api, ondeleted, onended }: Props = $props();
  let asking = $state<'no' | 'delete' | 'end'>('no');
  let ending = $state.raw<Ending>(KEEP);
  let typed = $state('');
  let busy = $state(false);
  let problem = $state<HubError | null>(null);

  function cancel(): void {
    if (busy) return;
    asking = 'no';
    typed = '';
    problem = null;
  }

  async function remove(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (busy || typed !== server.name) return;
    busy = true;
    problem = null;
    const answer = await api.delete(server.id, typed);
    busy = false;
    if (answer.ok) ondeleted();
    else problem = answer.error;
  }

  async function end(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (busy) return;
    busy = true;
    problem = null;
    const answer = await api.end(server.id, ending.input);
    busy = false;
    if (answer.ok) {
      cancel();
      onended();
    } else problem = answer.error;
  }
</script>

<li>
  <div class="line">
    <div>
      <b>{server.name}</b>
      <p>{server.account.label}, {server.type}, {server.location}</p>
      <p class:fault={server.state === 'FAILED'}>{stateOf(server)}</p>
      {#if endOf(server) !== null}<p>{endOf(server)}</p>{/if}
      {#if server.endFault != null}<p class="fault">Anima could not delete it and tries again: {server.endFault}</p>{/if}
    </div>
    {#if asking === 'no'}
      <div class="actions">
        <FormButton size="sm" aria-label="Automatic delete of {server.name}" onclick={() => { ending = KEEP; asking = 'end'; }}>Automatic delete</FormButton>
        <FormButton size="sm" aria-label="Delete server {server.name}" onclick={() => { asking = 'delete'; }}>Delete</FormButton>
      </div>
    {/if}
  </div>
  {#if asking === 'delete'}
    <form onsubmit={remove} novalidate>
      <p>{server.account.provider.name} deletes the server and its disk. It cannot be undone. Snapshots and backups there stay.</p>
      <Field label="Type {server.name} to delete it" error={problem === null ? undefined : problem.message}>
        {#snippet children(link)}<Input {...link} autocomplete="off" autocapitalize="off" spellcheck="false" bind:value={typed} />{/snippet}
      </Field>
      <div class="actions">
        <FormButton aria-disabled={busy} onclick={cancel}>Cancel</FormButton>
        <FormButton type="submit" tone="danger" {busy} aria-disabled={typed !== server.name}>Delete server</FormButton>
      </div>
    </form>
  {:else if asking === 'end'}
    <form onsubmit={end} novalidate>
      <EndingField bind:ending />
      {#if problem !== null}<p role="alert" class="fault">{problem.message}</p>{/if}
      <div class="actions">
        <FormButton aria-disabled={busy} onclick={cancel}>Cancel</FormButton>
        <FormButton type="submit" tone="primary" {busy}>Save</FormButton>
      </div>
    </form>
  {/if}
</li>

<style>
  li,
  form {
    display: grid;
    gap: var(--space-2);
  }

  .line {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-3);
    align-items: start;
    justify-content: space-between;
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

  .fault {
    color: var(--status-down);
  }
</style>
