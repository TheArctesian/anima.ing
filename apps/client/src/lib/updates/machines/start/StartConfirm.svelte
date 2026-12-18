<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { HubError, HubResult } from '$lib/hub/hub';
  import type { Rollout } from '../api';
  import { BY_THE_HUB, firstChoices, notConnected, notConnectedLine, STEPS_LINE, takeLine, type Offer } from './offer';

  interface Props {
    open: boolean;
    offer: Offer;
    start: (version: string, firstDeviceId: string | null) => Promise<HubResult<Rollout>>;
    onClose: () => void;
  }

  const { open, offer, start, onClose }: Props = $props();
  const id = $props.id();
  // "" is the default: the hub picks the first machine by ROL-025.
  let first = $state('');
  let busy = $state(false);
  let failure = $state<HubError | null>(null);
  const choices = $derived(firstChoices(offer));
  const away = $derived(notConnectedLine(notConnected(offer).length));

  // A machine that stopped being a choice (it went offline while the sheet was open) leaves the default.
  $effect(() => {
    if (first !== '' && !choices.some((machine) => machine.id === first)) first = '';
  });

  async function confirm(): Promise<void> {
    if (busy) return;
    busy = true;
    failure = null;
    const result = await start(offer.version, first === '' ? null : first);
    busy = false;
    if (result.ok) onClose();
    else failure = result.error;
  }
</script>

<Modal {open} title="Update machines to {offer.version}" {onClose} preset="md">
  <p>{takeLine(offer)}</p>
  <div class="first">
    <label for="{id}-first">First machine</label>
    <select id="{id}-first" bind:value={first}>
      <option value="">{BY_THE_HUB}</option>
      {#each choices as machine (machine.id)}<option value={machine.id}>{machine.name}</option>{/each}
    </select>
  </div>
  <p class="quiet">{STEPS_LINE}</p>
  {#if away !== null}<p>{away}</p>{/if}
  <p class="problem" role="alert">{failure?.message ?? ''}</p>
  {#snippet footer()}
    <FormButton onclick={onClose}>Cancel</FormButton>
    <!-- The label stays while the hub answers, so the button keeps its width (MOT-007). -->
    <FormButton tone="primary" data-autofocus aria-disabled={busy} aria-busy={busy} onclick={confirm}>Update machines</FormButton>
  {/snippet}
</Modal>

<style>
  p {
    margin: 0 0 var(--space-3);
    line-height: var(--leading-normal);
  }

  .quiet {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .first {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin-block-end: var(--space-3);
  }

  label {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  select {
    box-sizing: border-box;
    block-size: var(--space-8);
    padding: 0 var(--select-chevron-room) 0 var(--space-2);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background-color: transparent;
    color: var(--text);
    font: inherit;
    font-size: var(--text-md);
  }

  select:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  .problem {
    min-block-size: calc(var(--text-sm) * var(--leading-tight));
    margin: 0;
    padding-inline-start: var(--space-2);
    border-inline-start: var(--border-focus) solid transparent;
    font-size: var(--text-sm);
  }

  .problem:not(:empty) {
    border-inline-start-color: var(--status-down);
  }
</style>
