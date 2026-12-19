<script lang="ts">
  import { tick } from 'svelte';
  import { AdoptedAttempt } from './attempt.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { ApplicationRow } from '../list';
  import type { HostingStore } from '../store.svelte';
  import type { AdoptedStatus } from './api';
  import { ADOPT_AT_MACHINE, ADOPT_EXPLAINED, CHOICES, CONFIRM_SENTENCES, adoptedInput, adoptedMessage, asksAdoption, confirms, ended, isForAction, offersActions, type AdoptedChoice, type Adoption } from './adopted';

  /** HOST-031 (task H16): the controls of an open Compose project that Anima did not install; Anima never changes its file (R-211). */
  const { store, machineId, machineName, row, adoption }: { store: HostingStore; machineId: string; machineName: string; row: ApplicationRow; adoption: Adoption } = $props();

  const key = $derived(JSON.stringify([machineId, row.name, row.adoptedFolder, row.adoptedFiles]));
  const attempt = $derived(store.adoptedAttempts.get(key) ?? new AdoptedAttempt());
  const status = $derived(attempt.status);
  const problem = $derived(attempt.problem);
  const sending = $derived(attempt.sending);
  const reading = $derived(attempt.reading);
  let result = $state<HTMLParagraphElement>();
  let asking = $state.raw<AdoptedChoice | null>(null);
  let back: HTMLElement | undefined;

  const working = $derived(sending || (status !== null && !ended(status)));
  const askLabel = $derived(CHOICES.find((each) => each.choice === asking)?.label ?? '');

  const stale = $derived(status !== null && !ended(status) && problem !== '');
  const previous = $derived(status !== null && ended(status) && (sending || problem !== ''));

  function actionLabel(receipt: AdoptedStatus): string {
    if (receipt.action === 'UP') return receipt.pull ? 'Update' : 'Start';
    return receipt.action === 'STOP' ? 'Stop' : 'Restart';
  }

  $effect(() => {
    if (status === null || ended(status) || sending || reading || problem !== '') return;
    const timer = setTimeout(() => void read(), 2500);
    return () => clearTimeout(timer);
  });

  function choose(choice: AdoptedChoice, target: HTMLElement): void {
    if (working) return;
    if (!confirms(choice)) {
      void send(choice);
      return;
    }
    back = target;
    asking = choice;
  }

  async function send(choice: AdoptedChoice): Promise<void> {
    asking = null;
    const current = attempt;
    store.adoptedAttempts.set(key, current);
    current.sending = true;
    current.problem = '';
    const input = adoptedInput(machineId, row.name, choice);
    const answer = await store.adopted.queue(input);
    current.sending = false;
    if (!answer.ok) {
      current.problem = answer.error.message;
      return;
    }
    if (answer.value.id === '' || !isForAction(answer.value, input)) {
      current.problem = 'The Hub did not return a matching action receipt.';
      return;
    }
    follow(current, answer.value);
  }

  function follow(current: AdoptedAttempt, next: AdoptedStatus): void {
    current.status = next;
    if (next.state === 'done') void store.refreshMachine(machineId);
  }

  async function read(manual = false): Promise<void> {
    const current = attempt;
    const request = status;
    if (request === null || sending || reading) return;
    current.reading = true;
    const answer = await store.adopted.status(request.id);
    current.reading = false;
    if (!answer.ok || answer.value === null) {
      current.problem = 'The result of the action is unavailable. Read the same receipt again.';
      return;
    }
    if (answer.value.id !== request.id || !isForAction(answer.value, request)) {
      current.problem = 'The Hub returned a different action receipt.';
      return;
    }
    current.problem = '';
    follow(current, answer.value);
    if (manual && ended(answer.value)) {
      await tick();
      result?.focus();
    }
  }

</script>

<div class="adopted">
  <div class="stack">
    <div class="identity">
      <h3>Compose controls</h3>
      {#if adoption === 'adopted'}
        <span class="mark">Adopted at the machine</span>
      {/if}
    </div>
    <p class="sub">Observed on {machineName} · {row.state}</p>
    {#if adoption === 'adopted'}
      {#if row.adoptedFolder !== null}<p class="sub">Recorded folder <code>{row.adoptedFolder}</code></p>{/if}
      {#if row.adoptedFiles.length > 0}<p class="sub">{row.adoptedFiles.length === 1 ? 'File' : 'Files'} <code>{row.adoptedFiles.join(', ')}</code></p>{/if}
    {:else if adoption === 'unknown'}
      <p class="sub">The machine has not reported whether it adopted this project.</p>
    {/if}
  </div>
  {#if offersActions(adoption)}
    <div class="actions" role="group" aria-label="Actions for {row.name}">
      {#each CHOICES as each (each.choice)}
        <FormButton size="sm" aria-disabled={working} onclick={(event) => { choose(each.choice, event.currentTarget); }}>{each.label}</FormButton>
      {/each}
    </div>
  {/if}
  {#if problem !== '' && !stale}<p class="error" role="alert">{problem}</p>{/if}
  {#if status !== null}
    <section class="receipt" aria-label="Action receipt">
      <div class="stack">
        <div class="identity">
          <h3>{previous ? 'Previous action' : 'Action receipt'} · {actionLabel(status)}</h3>
          <span class="sub">Request <code>{status.id}</code></span>
        </div>
        {#if stale}
          <p class="error" role="alert">{problem}</p>
          <p class="sub">Last reported stage · <code>{status.state}</code></p>
        {:else}
          <p role="status" tabindex="-1" bind:this={result}>{adoptedMessage(status)}</p>
        {/if}
      </div>
      {#if !ended(status)}
        <FormButton size="sm" busy={reading} onclick={() => void read(true)}>{stale ? 'Read status again' : 'Read status'}</FormButton>
      {/if}
    </section>
  {/if}
  {#if asksAdoption(adoption, status)}
    <p><strong>{ADOPT_AT_MACHINE}</strong></p>
    <p class="sub">{ADOPT_EXPLAINED}</p>
  {/if}
</div>

{#if asking !== null}
  {@const choice = asking}
  <Modal open solid title="{askLabel} {row.name} on {machineName}" preset="sm" onClose={() => { asking = null; }} returnTo={() => back}>
    <div class="confirm">{#each CONFIRM_SENTENCES as sentence (sentence)}<p>{sentence}</p>{/each}</div>
    {#snippet footer()}
      <FormButton data-autofocus onclick={() => { asking = null; }}>Cancel</FormButton>
      <FormButton tone="primary" onclick={() => void send(choice)}>{askLabel} {row.name}</FormButton>
    {/snippet}
  </Modal>
{/if}

<style>
  .adopted {
    display: grid;
    gap: var(--space-2);
    grid-template-columns: minmax(0, 1fr);
    overflow-wrap: anywhere;
    padding-block: var(--space-3);
  }

  .stack {
    display: grid;
    gap: var(--space-1);
    min-inline-size: 0;
  }

  h3 {
    margin: 0;
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
  }

  p {
    margin: 0;
    line-height: var(--leading-normal);
  }

  .identity {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .mark {
    padding-inline: var(--space-2);
    border-radius: var(--radius-sm);
    background: var(--status-up-tint);
    color: var(--status-up-text);
    font-size: var(--text-xs);
  }

  .confirm {
    display: grid;
    gap: var(--space-3);
  }

  .actions, .receipt {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .receipt {
    align-items: center;
    justify-content: space-between;
    padding: var(--space-3) var(--space-4);
    border-radius: var(--radius-lg);
    border: var(--border-thin) solid var(--border-subtle);
    background: var(--surface-sunken);
  }

  .sub {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .error {
    color: var(--status-down-text);
    font-size: var(--text-sm);
  }

  code {
    font-family: var(--font-mono);
  }
</style>
