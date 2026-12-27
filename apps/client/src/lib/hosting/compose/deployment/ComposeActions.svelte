<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import { ended, type ApplyStatus } from '../api';

  interface Props {
    status: ApplyStatus | null;
    reviewing: boolean;
    unconfirmed: boolean;
    fromRepository: boolean;
    ready: boolean;
    sending: boolean;
    reading: boolean;
    problem: string;
    close: () => void;
    editDraft: () => Promise<void>;
    queueDirect: () => Promise<void>;
    queueRepository: () => Promise<void>;
    reviewDirect: () => void;
    newApply: () => void;
    readStatus: (id: string) => Promise<void>;
  }

  const {
    status, reviewing, unconfirmed, fromRepository, ready, sending, reading, problem,
    close, editDraft, queueDirect, queueRepository, reviewDirect, newApply, readStatus,
  }: Props = $props();
</script>

<div class="compose-actions">
  <FormButton aria-disabled={sending} onclick={close}>Close</FormButton>
  {#if reviewing}
    <FormButton aria-disabled={sending} onclick={() => void editDraft()}>Edit draft</FormButton>
    <FormButton tone="primary" busy={sending} onclick={() => void queueDirect()}>Queue apply</FormButton>
  {:else if status === null && unconfirmed}
    <FormButton aria-disabled={reading} onclick={newApply}>Prepare a different apply</FormButton>
  {:else if status === null}
    {#if fromRepository}
      <FormButton tone="primary" busy={sending} aria-disabled={!ready || reading} onclick={() => void queueRepository()}>Queue apply</FormButton>
    {:else}
      <FormButton tone="primary" aria-disabled={!ready || reading} onclick={reviewDirect}>Review deployment</FormButton>
    {/if}
  {:else if ended(status)}
    <FormButton tone={status.state === 'done' ? 'secondary' : 'primary'} onclick={newApply}>{status.reason === 'secret_failed' ? 'Prepare fresh apply' : 'New apply'}</FormButton>
  {:else if problem !== ''}
    <FormButton busy={reading} onclick={() => { if (status !== null) void readStatus(status.id); }}>Check status</FormButton>
  {/if}
</div>

<style>
  .compose-actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-2);
  }

  @media (max-width: 767.98px) {
    .compose-actions :global(button) {
      min-block-size: var(--target-min-touch);
      max-inline-size: 100%;
      block-size: auto;
      padding-inline: var(--space-2);
      white-space: normal;
      overflow-wrap: anywhere;
    }
  }
</style>
