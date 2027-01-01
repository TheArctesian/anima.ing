<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import type { HubError } from '$lib/hub/hub';
  import type { CloudApi, Install, Server } from './api';
  import { endOf, KEEP, type Ending } from './ending';
  import EndingField from './EndingField.svelte';
  import InstallCommand from './import/InstallCommand.svelte';
  import { stateOf } from './offer';

  interface Props {
    server: Server;
    api: Pick<CloudApi, 'delete' | 'end' | 'import' | 'forget'>;
    ondeleted: () => void;
    /** The list of servers changed, and Devices did not. */
    onchanged: () => void;
  }

  const { server, api, ondeleted, onchanged }: Props = $props();
  let asking = $state<'no' | 'delete' | 'end'>('no');
  let ending = $state.raw<Ending>(KEEP);
  let typed = $state('');
  let install = $state.raw<Install | null>(null);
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

  async function renew(): Promise<void> {
    if (busy || server.providerId == null) return;
    busy = true;
    problem = null;
    const answer = await api.import({ account: server.account.id, server: server.providerId, name: null });
    busy = false;
    if (!answer.ok) problem = answer.error;
    // The server is a device by now.
    else if (answer.value === null) onchanged();
    else install = answer.value;
  }

  async function forget(): Promise<void> {
    if (busy) return;
    busy = true;
    problem = null;
    const answer = await api.forget(server.id);
    busy = false;
    if (answer.ok) onchanged();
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
      onchanged();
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
    {#if asking === 'no' && install === null}
      {#if problem !== null}<p role="alert" class="fault">{problem.message}</p>{/if}
      <div class="actions">
        {#if server.takesInstall}<FormButton icon="carbon:terminal" size="sm" aria-label="Install command for {server.name}" aria-disabled={busy} onclick={renew}>Install command</FormButton>{/if}
        <FormButton icon="carbon:timer" size="sm" aria-label="Automatic delete of {server.name}" onclick={() => { problem = null; ending = KEEP; asking = 'end'; }}>Automatic delete</FormButton>
        <FormButton icon="carbon:trash-can" size="sm" aria-label="Delete server {server.name}" onclick={() => { problem = null; asking = 'delete'; }}>Delete</FormButton>
        {#if server.imported}<FormButton icon="carbon:subtract" size="sm" tone="ghost" aria-label="Remove {server.name} from this list" aria-disabled={busy} onclick={forget}>Remove from list</FormButton>{/if}
      </div>
    {/if}
  </div>
  {#if install !== null}
    <InstallCommand {install} server={server.name} ondone={() => { install = null; onchanged(); }} />
  {:else if asking === 'delete'}
    <form onsubmit={remove} novalidate>
      <p>{server.account.provider.name} deletes the server and its disk. It cannot be undone. Snapshots and backups there stay.</p>
      <Field label="Type {server.name} to delete it" error={problem === null ? undefined : problem.message}>
        {#snippet children(link)}<Input {...link} autocomplete="off" autocapitalize="off" spellcheck="false" bind:value={typed} />{/snippet}
      </Field>
      <div class="actions">
        <FormButton aria-disabled={busy} onclick={cancel}>Cancel</FormButton>
        <FormButton icon="carbon:trash-can" type="submit" tone="danger" {busy} aria-disabled={typed !== server.name}>Delete server</FormButton>
      </div>
    </form>
  {:else if asking === 'end'}
    <form onsubmit={end} novalidate>
      <EndingField bind:ending />
      {#if problem !== null}<p role="alert" class="fault">{problem.message}</p>{/if}
      <div class="actions">
        <FormButton aria-disabled={busy} onclick={cancel}>Cancel</FormButton>
        <FormButton icon="carbon:checkmark" type="submit" tone="primary" {busy}>Save</FormButton>
      </div>
    </form>
  {/if}
</li>

<style>
  li,
  .line,
  form {
    display: grid;
    gap: var(--space-2);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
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
