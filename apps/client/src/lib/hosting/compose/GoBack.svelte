<script lang="ts">
  import { tick, untrack } from 'svelte';
  import type { RollbackAttempt } from './deployment/rollbacks.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { queueReceipt } from './deployment/receipt';
  import { backEnded, backMessage, type BackCalls, type BackStatus } from './api';

  interface Props {
    calls: BackCalls;
    attempt: RollbackAttempt;
    applicationId: string;
    deviceId: string;
    onRestored: (deviceId: string) => void;
  }

  const props: Props = $props();
  // Keyed by attempt. A late answer must never use the next apply's props.
  const { calls, attempt, applicationId, deviceId, onRestored } = untrack(() => props);
  let panel = $state<HTMLElement>();
  let reviewing = $state(untrack(() => attempt.sending || attempt.uncertain || attempt.problem !== ''));
  let reviewHeading = $state<HTMLElement>();
  const back = $derived(attempt.back);

  // Only poll while mounted. A queue or receipt read already in flight can finish while closed.
  $effect(() => {
    if (!back || backEnded(back) || attempt.reading || attempt.problem !== '') return;
    const id = back.id;
    const timer = setTimeout(() => void read(id), 2500);
    return () => clearTimeout(timer);
  });

  async function review(): Promise<void> {
    reviewing = true;
    await tick();
    reviewHeading?.focus();
  }

  async function cancel(): Promise<void> {
    reviewing = false;
    if (!attempt.uncertain) attempt.problem = '';
    await tick();
    panel?.querySelector('button')?.focus();
  }

  function matches(target: BackStatus | null): boolean {
    return typeof target?.id === 'string' && target.id.trim() !== '' && target.applicationId === applicationId && target.deviceId === deviceId;
  }

  async function goBack(button: HTMLButtonElement): Promise<void> {
    if (!reviewing || attempt.sending || attempt.uncertain || back !== null) return;
    attempt.sending = true;
    attempt.problem = '';
    const answer = await calls.queue(applicationId);
    attempt.sending = false;
    if (!attempt.active) return;
    // Use the same explicit refusal codes as Compose deployment. A lost answer may hide an accepted request.
    if (!answer.ok && queueReceipt(answer, { applicationId, deviceId }) !== null) {
      attempt.problem = answer.error.message;
      return;
    }
    if (!answer.ok || !matches(answer.value)) {
      await unconfirmed(button, answer.ok ? answer.value : null);
      return;
    }
    reviewing = false;
    show(answer.value);
  }

  async function unconfirmed(button: HTMLButtonElement, target: BackStatus | null): Promise<void> {
    const focused = button.matches(':focus');
    attempt.uncertain = true;
    attempt.problem = target
      ? 'The Hub returned a different rollback receipt. Check the application before trying again.'
      : 'The Hub did not confirm this rollback. Check application History before trying again.';
    await tick();
    if (focused && (document.activeElement === button || document.activeElement === document.body)) panel?.querySelector<HTMLElement>('.error')?.focus();
  }

  function show(value: BackStatus): void {
    attempt.back = value;
    if (value.state === 'done') onRestored(value.deviceId);
  }

  async function read(id: string): Promise<void> {
    if (attempt.reading || back?.id !== id || backEnded(back)) return;
    attempt.reading = true;
    const answer = await calls.status(id);
    attempt.reading = false;
    if (!attempt.active) return;
    if (!answer.ok || answer.value === null) {
      attempt.problem = 'The rollback status is unavailable. Read the same receipt again.';
      return;
    }
    if (answer.value.id !== id || !matches(answer.value)) {
      attempt.problem = 'The Hub returned a different rollback receipt.';
      return;
    }
    attempt.problem = '';
    show(answer.value);
  }
</script>

<section bind:this={panel} class="back" aria-label="Earlier images">
  {#if back === null}
    {#if reviewing}
      <h3 tabindex="-1" bind:this={reviewHeading}>Roll back images for this application?</h3>
      <dl>
        <dt>Application ID</dt><dd><code>{applicationId}</code></dd>
        <dt>Device ID</dt><dd><code>{deviceId}</code></dd>
      </dl>
      <p>Use the earlier images kept on this device. Volumes keep their current data, which may be incompatible with the earlier version.</p>
      <div class="actions">
        <FormButton size="sm" disabled={attempt.sending} onclick={() => void cancel()}>Cancel rollback</FormButton>
        <FormButton size="sm" tone="primary" busy={attempt.sending} disabled={attempt.uncertain} onclick={(event) => void goBack(event.currentTarget)}>Queue image rollback</FormButton>
      </div>
    {:else}
      <h3>Image rollback</h3>
      <p>Use earlier images if the device kept them. This does not bring back data.</p>
      <FormButton size="sm" onclick={() => void review()}>Go back to earlier images</FormButton>
    {/if}
  {:else}
    <h3>Rollback receipt</h3>
    <p role="status">{attempt.problem !== '' ? 'Last observed. ' : ''}{backMessage(back)}</p>
    <div class="actions">
      <p class="identifier">Rollback ID <code>{back.id}</code></p>
      {#if !backEnded(back)}
        <FormButton size="sm" busy={attempt.reading} onclick={() => void read(back?.id ?? '')}>{attempt.problem === '' ? 'Read rollback status' : 'Read rollback status again'}</FormButton>
      {/if}
    </div>
  {/if}
  {#if attempt.problem !== ''}<p class="error" role="alert" tabindex="-1">{attempt.problem}</p>{/if}
</section>

<style>
  .back {
    display: grid;
    justify-items: start;
    gap: var(--space-2);
    grid-template-columns: minmax(0, 1fr);
    margin-block-start: var(--space-5);
    padding-block-start: var(--space-4);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  h3, p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  h3 {
    font-size: var(--text-md);
  }

  dl {
    display: grid;
    gap: var(--space-1);
    margin: 0;
    overflow-wrap: anywhere;
  }

  dl, .identifier { font-size: var(--text-sm); }
  dt, .identifier { color: var(--text-secondary); }
  dd { margin: 0; }
  code { font-family: var(--font-mono); }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .actions, dl, .identifier {
    min-inline-size: 0;
    max-inline-size: 100%;
  }

  .back :global(button) {
    max-inline-size: 100%;
    block-size: auto;
    min-block-size: var(--control-sm);
    white-space: normal;
    overflow-wrap: anywhere;
  }

  @media (max-width: 767.98px) {
    .back :global(button) { min-block-size: var(--target-min-touch); }
  }

  .error:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }

  .error {
    color: var(--status-down-text);
  }
</style>
