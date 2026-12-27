<script lang="ts">
  import type { HubError, HubResult } from '$lib/hub/hub';
  import FormButton from '../FormButton.svelte';
  import Modal from './Modal.svelte';

  interface Props {
    open: boolean;
    solid?: boolean;
    reflow?: boolean;
    title: string;
    body: string;
    lines?: readonly string[];
    confirmLabel: string;
    /** Runs once; on success the buttons stay off, so the owner leaves or sets `open` to false. */
    onConfirm: () => Promise<HubResult<unknown>>;
    onCancel: () => void;
  }

  const { open, solid = false, reflow = false, title, body, lines = [], confirmLabel, onConfirm, onCancel }: Props = $props();
  const descriptionId = $props.id();
  let busy = $state(false);
  let done = $state(false);
  let failure = $state<HubError | null>(null);

  // The request lock survives a close. Only its original showing may display the result.
  let showing = 0;
  $effect.pre(() => {
    if (!open) return;
    showing += 1;
    done = false;
    failure = null;
  });

  async function confirm(): Promise<void> {
    if (!open || busy || done) return;
    const started = showing;
    busy = true;
    failure = null;
    const result = await onConfirm();
    busy = false;
    if (!open || started !== showing) return;
    if (result.ok) done = true;
    else failure = result.error;
  }
</script>

<Modal {reflow} {open} {solid} {title} describedBy={descriptionId} onClose={onCancel} preset="sm" centered icon="carbon:warning">
  <p id={descriptionId}>{body}</p>
  {#if lines.length > 0}
    <ul>
      {#each lines as line (line)}<li>{line}</li>{/each}
    </ul>
  {/if}
  {#if failure !== null}
    <p class="failure" role="alert">{failure.message}</p>
  {/if}
  {#snippet footer()}
    <FormButton {reflow} data-autofocus onclick={onCancel}>Cancel</FormButton>
    <!-- The label stays while busy, so the button keeps its width and Cancel does not move (MOT-007); aria-busy says it works. -->
    <FormButton {reflow} tone="danger" onclick={confirm} aria-disabled={busy || done} aria-busy={busy}>
      {confirmLabel}
    </FormButton>
  {/snippet}
</Modal>

<style>
  p {
    margin: 0;
    line-height: var(--leading-normal);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: var(--space-3) 0 0;
    padding-inline-start: var(--space-5);
    line-height: var(--leading-normal);
  }

  .failure {
    margin-block-start: var(--space-3);
    color: var(--status-down-text);
  }
</style>
