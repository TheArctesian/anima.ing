<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { PlainConversation } from '../chat.svelte';

  const { chat }: { chat: PlainConversation } = $props();
  const summary = $derived(chat.summary);
</script>

{#if !chat.pending && chat.model && !chat.historyBlocked}
  {#if chat.plan.problem}
    <p role="alert">{chat.plan.problem}</p>
  {:else if chat.plan.count}
    <p>The estimated context is full. {chat.model} will use a summary of the first {chat.plan.count} exchanges.
      {#if summary.reusable(chat, chat.plan)?.count === chat.plan.count}
        You already approved this summary.
      {:else}
        Review it before sending.
      {/if}
      The full chat stays here.</p>
  {/if}
{/if}

<Modal open={summary.review !== null} title="Review conversation summary" preset="sm" onClose={() => summary.decide(false)}>
  <p>This summary will replace the first {summary.review?.count} exchanges in the model’s context. The full chat stays here.</p>
  <pre>{summary.review?.text}</pre>
  {#snippet footer()}
    <FormButton data-autofocus onclick={() => summary.decide(false)}>Cancel</FormButton>
    <FormButton tone="primary" onclick={() => summary.decide(true)}>Use summary and send</FormButton>
  {/snippet}
</Modal>

<style>
  p, pre { overflow-wrap: anywhere; white-space: pre-wrap; font-size: var(--text-sm); }
  pre { max-block-size: 40vh; overflow: auto; }
</style>
