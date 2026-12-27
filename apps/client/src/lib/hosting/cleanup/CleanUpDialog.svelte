<script lang="ts">
  import { onMount } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { ContainerStorage } from '$lib/containers/api';
  import type { DockerPruneMember } from '$lib/hub/generated/graphql';
  import type { CleanUpCalls, PruneStatus } from './api';
  import { CHOICES, ended, freeable, pruneMessage, removedLines, sameClasses } from './cleanup';

  interface Props {
    calls: CleanUpCalls;
    machine: { id: string; name: string };
    onClose: () => void;
    /** The wait between two reads of a queued clean-up. */
    every?: number;
  }

  const { calls, machine, onClose, every = 2000 }: Props = $props();
  const ids = $props.id();
  let chosen = $state<DockerPruneMember[]>(CHOICES.map((choice) => choice.member));
  let storage = $state.raw<ContainerStorage | null>(null);
  let estimateState = $state<'loading' | 'ready' | 'failed'>('loading');
  let prune = $state.raw<PruneStatus | null>(null);
  let busy = $state(false);
  let delayed = $state(false);
  const locked = $derived(busy && !delayed);
  let statusBusy = $state(false);
  let outcomeUnknown = $state(false);
  let receiptMismatch = $state(false);
  const receiptUnavailable = $derived(outcomeUnknown || receiptMismatch);
  let problem = $state('');
  let statusProblem = $state('');
  let receiptStatus = $state<HTMLParagraphElement>();

  $effect(() => {
    const id = machine.id;
    let active = true;
    storage = null;
    estimateState = 'loading';
    void calls.storage(id).then((answer) => {
      if (!active) return;
      if (answer.ok) storage = answer.value;
      estimateState = answer.ok ? 'ready' : 'failed';
    });
    return () => { active = false; };
  });

  $effect(() => {
    const current = prune;
    if (current === null || ended(current) || statusBusy || statusProblem !== '') return;
    const timer = setTimeout(() => void readStatus(current), every);
    return () => { clearTimeout(timer); };
  });

  async function readStatus(current: PruneStatus, source?: EventTarget | null): Promise<void> {
    if (statusBusy || prune !== current) return;
    statusBusy = true;
    try {
      const answer = await calls.status(current.id);
      if (prune !== current) return;
      if (!answer.ok) statusProblem = answer.error.message || 'The Hub could not read the cleanup receipt.';
      else if (answer.value?.id !== current.id || answer.value.deviceId !== current.deviceId
        || !sameClasses(current.what, answer.value.what)) {
        statusProblem = 'The Hub did not return the selected cleanup receipt.';
      } else {
        // The retry disappears. Only return its focus if the operator is still there.
        if (source === document.activeElement) receiptStatus?.focus();
        prune = answer.value;
        statusProblem = '';
      }
    } finally {
      statusBusy = false;
    }
  }

  // The Hub times out after ten seconds. Also bound the wait for a stalled platform token provider.
  $effect(() => {
    if (!busy || delayed) return;
    const timer = setTimeout(() => { delayed = true; }, 15_000);
    return () => clearTimeout(timer);
  });

  function dismiss(): void {
    if (!locked) onClose();
  }

  function reveal(node: HTMLElement): void {
    node.scrollIntoView?.({ block: 'center' });
  }

  function focusResult(node: HTMLElement): void {
    node.focus({ preventScroll: true });
    reveal(node);
  }

  function recoverFooterFocus(node: HTMLElement): void {
    // Replacing the action buttons can drop focus. Leave readers elsewhere in the dialog in place.
    if (document.activeElement === document.body) focusResult(node);
  }

  onMount(() => {
    const pending = calls.pending(machine.id);
    if (!pending) return;
    chosen = [...pending.what];
    busy = true;
    delayed = true;
    void observe(machine.id, pending.what, pending.result);
  });

  function queue(): void {
    if (busy || receiptUnavailable || chosen.length === 0) return;
    delayed = false;
    busy = true;
    problem = '';
    const deviceId = machine.id;
    const what = [...chosen];
    void observe(deviceId, what, calls.queue({ deviceId, what }));
  }

  async function observe(deviceId: string, what: DockerPruneMember[], result: ReturnType<CleanUpCalls['queue']>): Promise<void> {
    try {
      const answer = await result;
      if (!answer.ok) {
        outcomeUnknown = answer.error.code === 'unreachable' || answer.error.code === 'malformed';
        problem = outcomeUnknown
          ? 'Cleanup may have been queued. Check the machine before submitting again.'
          : answer.error.message || 'The Hub refused the cleanup request.';
      } else if (answer.value.deviceId !== deviceId || !sameClasses(what, answer.value.what)) {
        receiptMismatch = true;
        problem = 'The Hub did not return a receipt for the selected machine and classes.';
      } else prune = answer.value;
    } finally {
      busy = false;
    }
  }
</script>

<Modal open solid title="Clean up {machine.name}" describedBy="{ids}-about" preset="sm" onClose={dismiss}>
  <p class="identifier">Machine ID <code>{machine.id}</code></p>
  <p id="{ids}-about">Machine policy determines eligible resources. Volumes, protected resources, adopted containers and networks, and kept images stay in place.</p>
  {#if outcomeUnknown}
    <p>Selected classes: {CHOICES.filter((choice) => chosen.includes(choice.member)).map((choice) => choice.label).join(', ')}</p>
  {:else if prune === null}
    {#if estimateState === 'loading'}
      <p class="estimate" role="status">Reading Docker usage…</p>
    {:else if estimateState === 'failed'}
      <p class="estimate">Docker usage estimates are unavailable.</p>
    {:else}
      <p class="estimate">Estimates apply to the Docker engine as a whole.</p>
    {/if}
    <fieldset disabled={busy || receiptUnavailable}>
      <legend>Cleanup classes</legend>
      {#each CHOICES as choice (choice.member)}
        {@const free = freeable(storage, choice)}
        <label class="choice" class:selected={chosen.includes(choice.member)}>
          <input type="checkbox" value={choice.member} bind:group={chosen} />
          <span><strong>{choice.label}</strong>{#if estimateState === 'ready'}<span class="estimate">{free === null ? 'Estimate unavailable' : `Docker estimate ${free}`}</span>{/if}</span>
        </label>
      {/each}
    </fieldset>
    {#if busy}
      <p class="impact" role="status" tabindex="-1" {@attach delayed ? recoverFooterFocus : reveal}>{delayed ? 'Still waiting. Closing won’t cancel cleanup. Check the machine before submitting again.' : 'Waiting for the Hub to confirm cleanup…'}</p>
    {:else}
      <p class="impact" aria-live="polite">{chosen.length === 0 ? 'Select at least one class.' : 'Cleanup permanently removes eligible items in the selected classes.'}</p>
    {/if}
  {:else}
    {@const current = prune}
    {@const counts = removedLines(current)}
    <p role="status" tabindex="-1" bind:this={receiptStatus} {@attach focusResult}>{statusProblem === '' ? '' : 'Last observed · '}{pruneMessage(current)}</p>
    <dl class="receipt">
      <div><dt>Cleanup ID</dt><dd><code>{current.id}</code></dd></div>
      <div><dt>Selected classes</dt><dd>{CHOICES.filter((choice) => current.what.includes(choice.member)).map((choice) => choice.label).join(', ')}</dd></div>
    </dl>
    {#if counts.length > 0}
      <ul>{#each counts as line (line)}<li>{line}</li>{/each}</ul>
    {:else if current.state === 'done'}
      <p class="estimate">The machine did not report removal counts.</p>
    {/if}
    {#if statusProblem !== ''}
      <p class="error" role="alert" {@attach reveal}>{statusProblem}</p>
      <FormButton size="sm" tone="ghost" busy={statusBusy} onclick={(event) => void readStatus(current, event.currentTarget)}>Retry status</FormButton>
    {/if}
  {/if}
  {#if problem !== ''}<p class="error" role="alert" tabindex="-1" {@attach focusResult}>{problem}</p>{/if}
  {#snippet footer()}
    {#if prune === null && !receiptUnavailable && !(busy && delayed)}
      <FormButton reflow data-autofocus disabled={locked} onclick={dismiss}>Cancel</FormButton>
      <FormButton reflow tone="danger" {busy} aria-disabled={chosen.length === 0} onclick={queue}>Clean up</FormButton>
    {:else}
      <FormButton reflow data-autofocus onclick={onClose}>Close</FormButton>
    {/if}
  {/snippet}
</Modal>

<style>
  fieldset {
    display: grid;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    border: 0;
  }

  legend {
    font-weight: var(--weight-medium);
    margin-block-end: var(--space-2);
  }

  .impact {
    border-inline-start: var(--border-focus) solid var(--status-warning);
    padding-inline-start: var(--space-3);
    font-size: var(--text-sm);
  }

  .choice {
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    padding: var(--space-3);
    display: flex;
    align-items: start;
    gap: var(--space-2);
  }

  .choice.selected { background: var(--surface-raised); }
  .choice .estimate { display: block; }
  .identifier { overflow-wrap: anywhere; }
  .identifier,
  .estimate,
  dt {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .receipt {
    background: var(--surface-raised);
    border-radius: var(--radius-md);
    padding: var(--space-4);
    display: grid;
    gap: var(--space-3);
    margin: 0;
  }

  dd {
    margin: var(--space-1) 0 0;
    overflow-wrap: anywhere;
  }

  [role="alert"]:focus,
  [role="status"]:focus {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-thin);
  }

  .error {
    color: var(--status-down-text);
  }
</style>
