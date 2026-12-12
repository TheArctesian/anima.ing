<script lang="ts">
  import { onDestroy, tick } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { ApplicationRow } from '../list';
  import type { HostingStore } from '../store.svelte';
  import type { AdoptedStatus } from './api';
  import { ADOPT_AT_MACHINE, ADOPT_EXPLAINED, CHOICES, CONFIRM_SENTENCES, adoptedInput, adoptedMessage, asksAdoption, confirms, ended, isForAction, offersActions, type AdoptedChoice, type Adoption } from './adopted';

  /** HOST-031 (task H16): the controls of an open Compose project that Anima did not install; Anima never changes its file (R-211). */
  const { store, machineId, machineName, row, adoption }: { store: HostingStore; machineId: string; machineName: string; row: ApplicationRow; adoption: Adoption } = $props();

  let status = $state.raw<AdoptedStatus | null>(null);
  let problem = $state('');
  let sending = $state(false);
  let reading = $state(false);
  let result = $state<HTMLParagraphElement>();
  let asking = $state.raw<AdoptedChoice | null>(null);
  let back: HTMLElement | undefined;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let alive = true;

  const working = $derived(sending || (status !== null && !ended(status)));
  const askLabel = $derived(CHOICES.find((each) => each.choice === asking)?.label ?? '');

  onDestroy(() => {
    alive = false;
    clearTimeout(timer);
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
    sending = true;
    problem = '';
    clearTimeout(timer);
    const input = adoptedInput(machineId, row.name, choice);
    const answer = await store.adopted.queue(input);
    sending = false;
    if (!alive) return;
    if (!answer.ok) {
      problem = answer.error.message;
      return;
    }
    if (answer.value.id === '' || !isForAction(answer.value, input)) {
      problem = 'The Hub did not return a matching action receipt.';
      return;
    }
    follow(answer.value);
  }

  function follow(next: AdoptedStatus): void {
    status = next;
    if (next.state === 'done') void store.refreshMachine(machineId);
    if (!ended(next)) timer = setTimeout(() => void read(), 2500);
  }

  async function read(manual = false): Promise<void> {
    const request = status;
    if (request === null || sending || reading) return;
    clearTimeout(timer);
    reading = true;
    const answer = await store.adopted.status(request.id);
    reading = false;
    if (!alive) return;
    if (!answer.ok || answer.value === null) {
      problem = 'The result of the action is unavailable. Read the same receipt again.';
      return;
    }
    if (answer.value.id !== request.id || !isForAction(answer.value, request)) {
      problem = 'The Hub returned a different action receipt.';
      return;
    }
    problem = '';
    follow(answer.value);
    if (manual && ended(answer.value)) {
      await tick();
      result?.focus();
    }
  }

</script>

<div class="adopted">
  {#if adoption === 'adopted'}
    <p class="line">
      <span class="mark">Adopted at the machine</span>
      {#if row.adoptedFolder !== null}<span class="path">Recorded folder <code>{row.adoptedFolder}</code></span>{/if}
      {#if row.adoptedFiles.length > 0}<span class="path">{row.adoptedFiles.length === 1 ? 'file' : 'files'} <code>{row.adoptedFiles.join(', ')}</code></span>{/if}
    </p>
  {:else if adoption === 'unknown'}
    <p class="sub">The machine has not reported whether it adopted this project.</p>
  {/if}
  {#if offersActions(adoption)}
    <div class="actions" role="group" aria-label="Actions for {row.name}">
      {#each CHOICES as each (each.choice)}
        <FormButton size="sm" aria-disabled={working} onclick={(event) => { choose(each.choice, event.currentTarget); }}>{each.label}</FormButton>
      {/each}
    </div>
  {/if}
  {#if status !== null}
    <p class="sub" role="status" tabindex="-1" bind:this={result}>{adoptedMessage(status)}</p>
    <div class="receipt">
      <p class="sub">Request <code>{status.id}</code></p>
      {#if !ended(status)}
        <FormButton size="sm" busy={reading} onclick={() => void read(true)}>{problem === '' ? 'Read status' : 'Read status again'}</FormButton>
      {/if}
    </div>
  {/if}
  {#if problem !== ''}<p class="error" role="alert">{problem}</p>{/if}
  {#if asksAdoption(adoption, status)}
    <p class="line"><strong>{ADOPT_AT_MACHINE}</strong></p>
    <p class="sub">{ADOPT_EXPLAINED}</p>
  {/if}
</div>

{#if asking !== null}
  {@const choice = asking}
  <Modal open title="{askLabel} {row.name} on {machineName}" preset="sm" onClose={() => { asking = null; }} returnTo={() => back}>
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
    padding-inline-start: var(--space-6);
  }

  p {
    margin: 0;
    line-height: var(--leading-normal);
  }

  .line {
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
    overflow-wrap: anywhere;
  }

  .sub,
  .path {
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
