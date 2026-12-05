<script lang="ts">
  import { onDestroy } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { ApplicationRow } from '../list';
  import type { HostingStore } from '../store.svelte';
  import type { RemovalStatus } from './api';
  import { confirmed, ended, losses, projectVolumes, removalMessage } from './removal';

  /** HSE-026 (task H59): Remove of an application says what goes and what stays; Anima removes only what it installed. */
  const { store, machineId, machineName, row }: { store: HostingStore; machineId: string; machineName: string; row: ApplicationRow } = $props();

  let opener = $state.raw<HTMLElement | null>(null);
  /** Focus goes back to Remove after the dialog closes. */
  let back: HTMLElement | undefined;
  let volumes = $state(false);
  let images = $state(false);
  let typed = $state('');
  let named = $state.raw<readonly string[] | null>(null);
  let status = $state.raw<RemovalStatus | null>(null);
  let problem = $state('');
  let sending = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;
  let open = false;

  const applicationId = $derived(row.managedApplicationId);
  const lines = $derived(losses(row.containers.map((container) => container.name), named, { volumes, images }));
  const ready = $derived(confirmed(typed, row.name) && !sending);

  onDestroy(() => {
    open = false;
    clearTimeout(timer);
  });

  async function show(target: HTMLElement): Promise<void> {
    opener = target;
    back = target;
    open = true;
    volumes = false;
    images = false;
    typed = '';
    status = null;
    problem = '';
    named = null;
    if (applicationId === null) return;
    const storage = await store.storage(machineId);
    if (open && storage.ok) named = projectVolumes(row.name, storage.value.volumes);
  }

  function close(): void {
    if (sending) return;
    open = false;
    clearTimeout(timer);
    opener = null;
  }

  async function remove(): Promise<void> {
    if (applicationId === null || !ready || status !== null) return;
    sending = true;
    problem = '';
    const answer = await store.removal.queue({ applicationId, volumes, images });
    sending = false;
    if (!open) return;
    if (!answer.ok) {
      problem = answer.error.message;
      return;
    }
    follow(answer.value);
  }

  function follow(next: RemovalStatus): void {
    status = next;
    if (next.state === 'done') void store.refreshMachine(machineId);
    if (!ended(next)) timer = setTimeout(() => void read(next.id), 2500);
  }

  async function read(id: string): Promise<void> {
    const answer = await store.removal.status(id);
    if (!open) return;
    if (!answer.ok || answer.value === null) {
      problem = 'The result of the removal is not available. Check it again.';
      return;
    }
    problem = '';
    follow(answer.value);
  }
</script>

<FormButton size="sm" tone="ghost" aria-label="Remove {row.name}" onclick={(event) => void show(event.currentTarget)}>Remove</FormButton>

{#if opener !== null}
  <Modal open title="Remove {row.name} from {machineName}" preset="sm" onClose={close} returnTo={() => back}>
    {#if applicationId === null}
      <p>Anima did not install {row.name}, so Anima cannot remove it. Nothing is removed from here.</p>
      <dl>
        <dt>To remove it</dt>
        <dd>On {machineName}, stop and remove it with the program that started it, for example <code>docker compose down</code>{#if row.folder !== null} in <code>{row.folder}</code>{:else} in its folder{/if}. Its volumes stay unless you name them.</dd>
      </dl>
    {:else if status === null}
      <p>Anima installed {row.name}. Its containers and networks are removed from {machineName}. You cannot undo this.</p>
      <dl>
        {#each lines as line (line.text)}<dt>{line.label}</dt><dd class:gone={line.gone}>{line.text}</dd>{/each}
      </dl>
      <label class="option"><input type="checkbox" bind:checked={volumes} /> <span>Also delete its volumes and their data<small>The machine refuses it unless its setting "The hub may delete volumes" is on.</small></span></label>
      <label class="option"><input type="checkbox" bind:checked={images} /> <span>Also remove its images<small>An image that another container uses stays.</small></span></label>
      <label class="name">Type {row.name} to remove it
        <Input bind:value={typed} autocomplete="off" spellcheck={false} />
      </label>
    {:else}
      <p role="status">{removalMessage(status)}</p>
      <p class="note">Removal ID <code>{status.id}</code></p>
    {/if}
    {#if problem !== ''}<p class="error" role="alert">{problem}</p>{/if}
    {#snippet footer()}
      <FormButton data-autofocus aria-disabled={sending} onclick={close}>{applicationId === null || status !== null ? 'Close' : 'Cancel'}</FormButton>
      {#if applicationId !== null && status === null}
        <FormButton tone="danger" busy={sending} aria-disabled={!ready} onclick={() => void remove()}>Remove {row.name}</FormButton>
      {:else if status !== null && problem !== ''}
        <FormButton onclick={() => void read(status?.id ?? '')}>Check again</FormButton>
      {/if}
    {/snippet}
  </Modal>
{/if}

<style>
  p {
    margin: 0 0 var(--space-3);
    line-height: var(--leading-normal);
  }

  dl {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: var(--space-2) var(--space-4);
    margin: 0 0 var(--space-3);
    font-size: var(--text-sm);
  }

  dt {
    font-weight: 500;
  }

  dd {
    margin: 0;
    color: var(--text-secondary);
  }

  dd.gone {
    color: var(--status-down);
  }

  .option {
    display: flex;
    gap: var(--space-2);
    align-items: start;
    margin-block-end: var(--space-3);
  }

  .option span,
  .name {
    display: grid;
    gap: var(--space-1);
  }

  small,
  .note {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .error {
    color: var(--status-down);
  }

  code {
    font-family: var(--font-mono);
  }
</style>
