<script lang="ts">
  import { onDestroy } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { ApplicationRow } from '../list';
  import type { HostingStore } from '../store.svelte';
  import type { RemovalStatus } from './api';
  import type { RemovalPlan } from './plan';
  import RemovalImpact from './RemovalImpact.svelte';
  import { confirmed, ended, removalMessage, uncertainRemoval } from './removal';

  /** HSE-026 (task H59): Remove of an application says what goes and what stays; Anima removes only what it installed. */
  const { store, machineId, machineName, row }: { store: HostingStore; machineId: string; machineName: string; row: ApplicationRow } = $props();

  let opener = $state.raw<HTMLElement | null>(null);
  /** Focus goes back to Remove after the dialog closes. */
  let back: HTMLElement | undefined;
  let volumes = $state(false);
  let images = $state(false);
  let typed = $state('');
  let plan = $state.raw<RemovalPlan | null>(null);
  let planning = $state(false);
  let planProblem = $state('');
  let status = $state.raw<RemovalStatus | null>(null);
  let problem = $state('');
  let sending = $state(false);
  let reading = $state(false);
  let unverifiedSubmission = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;
  let cycle = 0;

  const applicationId = $derived(row.managedApplicationId);
  const ready = $derived(confirmed(typed, row.name) && !sending && !unverifiedSubmission);

  onDestroy(() => {
    cycle += 1;
    clearTimeout(timer);
  });

  async function show(target: HTMLElement): Promise<void> {
    opener = target;
    back = target;
    cycle += 1;
    volumes = false;
    images = false;
    typed = '';
    status = null;
    problem = '';
    reading = false;
    unverifiedSubmission = false;
    await readPlan();
  }

  async function readPlan(): Promise<void> {
    const id = applicationId;
    if (id === null || planning) return;
    const current = cycle;
    plan = null;
    planProblem = '';
    planning = true;
    const result = await store.removal.review(machineId, id);
    if (current !== cycle) return;
    planning = false;
    if (result.ok) plan = result.value;
    else planProblem = 'The Hub could not read the removal impact for this selection.';
  }

  function close(): void {
    if (sending) return;
    cycle += 1;
    clearTimeout(timer);
    planning = false;
    opener = null;
    if (status?.state === 'done') void store.refreshMachine(machineId);
  }

  function exact(next: RemovalStatus): boolean {
    return next.applicationId === applicationId && next.deviceId === machineId;
  }

  async function remove(): Promise<void> {
    if (applicationId === null || !ready || status !== null) return;
    sending = true;
    problem = '';
    const current = cycle;
    const answer = await store.removal.queue({ applicationId, volumes, images });
    sending = false;
    if (current !== cycle) return;
    if (!answer.ok) {
      unverifiedSubmission = uncertainRemoval(answer.error.code);
      problem = unverifiedSubmission
        ? 'The Hub did not confirm the request. Check application History before submitting another removal.'
        : answer.error.message;
      return;
    }
    if (!exact(answer.value)) {
      unverifiedSubmission = true;
      problem = 'The returned receipt did not match this application and machine. Check application History.';
      return;
    }
    follow(answer.value);
  }

  function follow(next: RemovalStatus): void {
    clearTimeout(timer);
    status = next;
    if (!ended(next)) timer = setTimeout(() => void read(next.id), 2500);
  }

  async function read(id: string): Promise<void> {
    if (reading || status?.id !== id) return;
    clearTimeout(timer);
    reading = true;
    const current = cycle;
    const answer = await store.removal.status(id);
    if (current !== cycle) return;
    reading = false;
    if (!answer.ok || answer.value === null || answer.value.id !== id || !exact(answer.value)) {
      problem = 'The latest state of this receipt is unavailable. Check it again.';
      return;
    }
    problem = '';
    follow(answer.value);
  }
</script>

<FormButton size="sm" tone="ghost" aria-label="Remove {row.name}" onclick={(event) => void show(event.currentTarget)}>Remove</FormButton>

{#if opener !== null}
  <Modal open solid title="Remove {row.name} from {machineName}" preset="sm" onClose={close} returnTo={() => back}>
    {#if applicationId === null}
      <p>Anima did not install {row.name}, so Anima cannot remove it. Nothing is removed from here.</p>
      <dl>
        <dt>To remove it</dt>
        <dd>On {machineName}, stop and remove it with the program that started it, for example <code>docker compose down</code> in its project folder. Its volumes stay unless you name them.</dd>
      </dl>
    {:else if status === null}
      <p>Anima installed {row.name} on {machineName}. Review the observed impact. The Hub uses the application’s current machine when you confirm.</p>
      <RemovalImpact {plan} loading={planning} />
      {#if planProblem !== ''}<p class="error" role="alert">{planProblem}</p>{/if}
      {#if !planning && (planProblem !== '' || plan?.routeRead !== 'observed')}
        <FormButton size="sm" tone="ghost" onclick={() => void readPlan()}>Read impact again</FormButton>
      {/if}
      <label class="option"><input type="checkbox" bind:checked={volumes} /> <span>Also delete managed volumes, bind data and retained copies<small>The machine refuses it unless its setting "The hub may delete volumes" is on.</small></span></label>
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
        <FormButton busy={reading} pendingLabel="Reading receipt" onclick={() => void read(status?.id ?? '')}>Check again</FormButton>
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
