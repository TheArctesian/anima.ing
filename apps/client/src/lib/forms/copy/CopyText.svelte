<script lang="ts">
  import FormButton from '../FormButton.svelte';

  interface Props {
    label: string;
    /** May be a secret: never logged, put in an attribute or announced (LOG-007). */
    text: string;
    shown?: string;
    buttonLabel?: string;
    /** The clipboard refused the text: an owner that covers a part of it shows it now, so that it can be selected. */
    onfailed?: () => void;
  }

  const { label, text, shown = text, buttonLabel = 'Copy', onfailed }: Props = $props();
  const id = $props.id();
  let copy = $state<'idle' | 'copied' | 'failed'>('idle');

  async function copyText(): Promise<void> {
    try {
      await navigator.clipboard.writeText(text);
      copy = 'copied';
    } catch {
      // No clipboard, or the system refused it; the text stays selectable.
      copy = 'failed';
      onfailed?.();
    }
  }
</script>

<div class="copy" role="group" aria-labelledby="{id}-label">
  <span class="label" id="{id}-label">{label}</span>
  <div class="row">
    <!-- Plain text, not a live region: a screen reader reads it only when the operator moves to it (LOG-007). -->
    <code class="text">{shown}</code>
    <FormButton tabindex={0} size="sm" onclick={copyText}>{buttonLabel}</FormButton>
  </div>
  <!-- The live region holds only the outcome of Copy, never the text. -->
  <p class="outcome" role="status">{copy === 'copied' ? 'Copied.' : copy === 'failed' ? 'Could not copy. Select the text and copy it.' : ''}</p>
</div>

<style>
  .copy {
    display: grid;
    gap: var(--space-1);
  }

  .label {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .row {
    display: flex;
    align-items: start;
    gap: var(--space-2);
  }

  .text {
    flex: 1 1 0;
    min-inline-size: 0;
    padding: var(--space-2) var(--space-3);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    font-family: var(--font-mono);
    font-size: var(--text-sm);
    line-height: var(--leading-normal);
    word-break: break-all;
    user-select: all;
  }

  /* One line is reserved, so the outcome moves nothing below (MOT-007). */
  .outcome {
    margin: 0;
    min-block-size: calc(var(--text-sm) * var(--leading-normal));
    font-size: var(--text-sm);
    line-height: var(--leading-normal);
  }
</style>
