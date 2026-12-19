<script lang="ts">
  import type { PlainConversation } from '../chat.svelte';
  import { MAX_SYSTEM } from '../record';

  const { chat }: { chat: PlainConversation } = $props();
  const disabled = $derived(chat.pending !== null || chat.cancelling || chat.historyBlocked);
  const levels = Array.from({ length: 21 }, (_, index) => index / 10);
</script>

<details>
  <summary>Chat settings{chat.customized ? ' · Custom' : ''}</summary>
  <label>
    System prompt
    <textarea rows="2" maxlength={MAX_SYSTEM} bind:value={chat.system} {disabled}
      placeholder="Instructions for every reply in this chat"></textarea>
  </label>
  <label>
    Temperature
    <select bind:value={chat.temperature} {disabled}>
      <option value={null}>Model default</option>
      {#each levels as level (level)}
        <option value={level}>{level.toFixed(1)}</option>
      {/each}
    </select>
    Lower values make replies more predictable.
  </label>
</details>

<style>
  details {
    font-size: var(--text-sm);
    color: var(--text-secondary);
  }

  label {
    display: block;
    margin-block-start: var(--space-2);
  }

  textarea,
  select {
    padding: var(--space-1);
    background: var(--surface-raised);
    color: var(--text);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    font: inherit;
  }

  textarea {
    display: block;
    box-sizing: border-box;
    inline-size: 100%;
    resize: vertical;
  }
</style>
