<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { HubError, HubResult } from '$lib/hub/hub';
  import type { Rollout, RolloutPlan } from '../api';
  import { BY_THE_HUB, firstChoices, notConnected, notConnectedLine, STEPS_LINE, takeLine, type Offer } from './offer';
  import { PLAN_FAILED_LINE, planView, READING_LINE, THEN_LINE } from './plan';

  interface Props {
    open: boolean;
    offer: Offer;
    /** The steps that the start would keep, read again for each first machine (OD-W72). */
    plan: (version: string, firstDeviceId: string | null) => Promise<HubResult<RolloutPlan>>;
    start: (version: string, firstDeviceId: string | null) => Promise<HubResult<Rollout>>;
    onClose: () => void;
  }

  const { open, offer, plan, start, onClose }: Props = $props();
  const id = $props.id();
  // "" is the default: the hub picks the first machine by ROL-025.
  let first = $state('');
  let busy = $state(false);
  let failure = $state<HubError | null>(null);
  // Null while the hub reads the plan of the choice in the sheet.
  let planned = $state.raw<HubResult<RolloutPlan> | null>(null);
  let asked = 0;
  const version = $derived(offer.version);
  const choices = $derived(firstChoices(offer));
  const away = $derived(notConnectedLine(notConnected(offer).length));
  const view = $derived(planned?.ok === true ? planView(planned.value) : null);

  // A machine that stopped being a choice (it went offline while the sheet was open) leaves the default.
  $effect(() => {
    if (first !== '' && !choices.some((machine) => machine.id === first)) first = '';
  });

  // Each open sheet and each first machine reads the plan again; an answer to an older choice is dropped. The start never waits for it.
  $effect(() => {
    if (!open) return;
    const chosen = first === '' ? null : first;
    asked += 1;
    const ask = asked;
    planned = null;
    void plan(version, chosen).then((result) => {
      if (ask === asked) planned = result;
    });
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

<Modal {open} solid title="Update machines to {offer.version}" {onClose} preset="md">
  <p>{takeLine(offer)}</p>
  <div class="first">
    <label for="{id}-first">First machine</label>
    <select id="{id}-first" bind:value={first}>
      <option value="">{BY_THE_HUB}</option>
      {#each choices as machine (machine.id)}<option value={machine.id}>{machine.name}</option>{/each}
    </select>
  </div>
  {#if view === null}
    <p class="quiet">{planned === null ? READING_LINE : STEPS_LINE}</p>
    {#if planned !== null}<p class="notice" role="status">{PLAN_FAILED_LINE}</p>{/if}
    {#if away !== null}<p>{away}</p>{/if}
  {:else}
    {#if view.refusal !== null}<p class="notice" role="status">{view.refusal}</p>{/if}
    {#if view.first !== null}<p>{view.first}</p>{/if}
    {#if view.steps.length > 0}
      <p class="quiet">{THEN_LINE}</p>
      <ul class="steps" aria-label="Remaining steps">
        {#each view.steps as step (step.number)}<li><strong>Step {step.number}</strong> {step.names}</li>{/each}
      </ul>
    {/if}
    {#if view.away !== null}<p>{view.away}</p>{/if}
  {/if}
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

  /* The sentence stays --text; the bar beside it marks the fault, never colour alone (UI-003). */
  .notice {
    padding-inline-start: var(--space-2);
    border-inline-start: var(--border-focus) solid var(--status-down);
    font-size: var(--text-sm);
  }

  .steps {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: 0 0 var(--space-3);
    padding: 0;
    list-style: none;
    font-size: var(--text-sm);
    line-height: var(--leading-normal);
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
