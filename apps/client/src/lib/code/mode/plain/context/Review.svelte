<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import { edgeFade } from '$lib/scroll/edges';
  import type { PlainConversation } from '../chat.svelte';

  const { chat }: { chat: PlainConversation } = $props();
  const summary = $derived(chat.summary);

  function exchanges(count: number): string {
    return count === 1 ? 'the first exchange' : 'the first ' + count + ' exchanges';
  }

  function cancel(): void {
    // Restore the draft while the review is still open. There is no running model request to cancel.
    if (summary.review) void chat.stop();
  }
</script>

{#if !chat.pending && chat.model && !chat.historyBlocked}
  {#if chat.plan.problem}
    <p role="alert">{chat.plan.problem}</p>
  {:else if chat.plan.count}
    <p>The estimated context is full. {chat.model} will use a summary of {exchanges(chat.plan.count)}.
      {#if summary.reusable(chat, chat.plan)?.count === chat.plan.count}
        You already approved this summary.
      {:else}
        Review it before sending.
      {/if}
      The full chat stays here.</p>
  {/if}
{/if}

<Modal reflow solid open={summary.review !== null} title="Review conversation summary" preset="sm" onClose={cancel}>
  <p>This summary will replace {exchanges(summary.review?.count ?? 0)} in the model’s context. The full chat stays here.</p>
  <pre role="region" aria-label="Proposed summary" {@attach node => edgeFade(node, true)}>{summary.review?.text}</pre>
  {#snippet footer()}
    <FormButton data-autofocus data-summary-enter={summary.fromEditor ? '' : undefined} onclick={cancel}>Cancel</FormButton>
    <FormButton tone="primary" onclick={() => summary.decide(true)}>Use summary and send</FormButton>
  {/snippet}
</Modal>

<style>
  p, pre { overflow-wrap: anywhere; white-space: pre-wrap; font-size: var(--text-sm); }
  pre { max-block-size: 40vh; overflow: auto; }
  /* Firefox may focus the safe action without :focus-visible after Enter in an editor. */
  :global(button[data-summary-enter]:focus:not(:focus-visible)),
  pre:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }
</style>
