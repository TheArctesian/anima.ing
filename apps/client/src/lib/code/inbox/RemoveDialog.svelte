<script lang="ts">
  import { REMOVE_QUESTION } from '$lib/agent-threads/listing/listing';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';

  interface Props {
    /** How many threads would leave the list; 0 while the dialog is shut. */
    count: number;
    onRemove: () => void;
    onClose: () => void;
  }

  const { count, onRemove, onClose }: Props = $props();
  const description = $props.id();
  const many = $derived(count > 1);
</script>

<!-- Asks before threads leave the list: Anima's "Remove from the list" in place of T3's Delete. -->
<Modal open={count > 0} title={many ? `Remove ${String(count)} threads from the list` : 'Remove from the list'} {onClose} preset="sm" describedBy={description} centered reflow warning>
  <p id={description}>
    {#if many}
      Removing these threads also clears their pins, archive status and custom titles. The session files of Claude Code or Codex stay on disk.
    {:else}
      {REMOVE_QUESTION}
    {/if}
  </p>
  <div class="acts">
    <FormButton data-autofocus onclick={onClose}>{many ? 'Keep them' : 'Keep it'}</FormButton>
    <FormButton tone="danger" onclick={onRemove}>Remove from the list</FormButton>
  </div>
</Modal>

<style>
  .acts {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    justify-content: flex-end;
  }
</style>
