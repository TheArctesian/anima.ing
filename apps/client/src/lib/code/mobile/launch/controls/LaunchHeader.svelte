<script lang="ts">
  import type { Snippet } from 'svelte';
  import ConfirmModal from '$lib/forms/modal/ConfirmModal.svelte';
  import CodeIcon from '$lib/code/icons/CodeIcon.svelte';

  interface Props {
    project: boolean;
    creating: boolean;
    saved: boolean;
    disabled: boolean;
    dirty: boolean;
    back: () => void;
    differentThread: () => void;
    children: Snippet;
  }

  const { project, creating, saved, disabled, dirty, back, differentThread, children }: Props = $props();
  let discarding = $state(false);

  function requestThread(): void {
    if (dirty) discarding = true;
    else differentThread();
  }
</script>

<header class="chat-header">
  <button type="button" class="icon-button" aria-label={project ? "Back to Code" : "History"} onclick={back}>
    <CodeIcon name={project ? "arrow-left" : "history"} size="lg" />
  </button>
  <h1 id="remote-launch-title">{creating ? (saved ? 'Saved project' : 'New project') : 'Anima Code'}</h1>
  {#if creating}
    {@render children()}
  {:else}
    <button type="button" class="icon-button" aria-label="New thread" {disabled} onclick={requestThread}>
      <CodeIcon name="square-pen" size="lg" />
    </button>
  {/if}
</header>

<ConfirmModal open={discarding} solid reflow title="Discard draft?"
  body="Starting a new thread will clear your unsent message and attachments."
  confirmLabel="Discard draft" onCancel={() => { discarding = false; }}
  onConfirm={() => {
    discarding = false;
    if (!disabled) differentThread();
    return Promise.resolve({ ok: true, value: undefined });
  }} />
