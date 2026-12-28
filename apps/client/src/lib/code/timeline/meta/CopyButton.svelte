<script lang="ts">
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import Tooltip from '../../kit/Tooltip.svelte';

  interface Props {
    text: string;
    /** What it copies: "Copy message" or "Copy code". */
    label?: string;
    /** The check in the accent colour: T3 Code tints the check of a message, not the check of a code block. */
    tint?: boolean;
    /** Code blocks can show the error beside the controls, including on screens without hover. */
    inlineFailure?: boolean;
  }

  const { text, label = 'Copy message', tint = true, inlineFailure = false }: Props = $props();
  let copy = $state<'idle' | 'writing' | 'copied' | 'failed'>('idle');
  const busy = $derived(copy === 'writing' || copy === 'copied');
  const SHOWN_MS = 2000;
  const words = $derived(copy === 'copied' ? 'Copied' : copy === 'failed' ? 'Could not copy' : label);

  const showFailure = $derived(inlineFailure && copy === 'failed');
  let timer: ReturnType<typeof setTimeout> | undefined;

  async function copyText(button: HTMLButtonElement): Promise<void> {
    // Keep focus through the clipboard permission prompt and ignore repeat activations.
    if (busy) return;
    copy = 'writing';
    clearTimeout(timer);
    try {
      await navigator.clipboard.writeText(text);
      copy = 'copied';
    } catch {
      copy = 'failed';
      // Wrapping a snippet can leave the focused button partly behind the header.
      // Only reveal the retry while focus still belongs to this action.
      if (inlineFailure && document.activeElement === button) {
        button.scrollIntoView({ block: 'nearest', inline: 'nearest', behavior: 'instant' });
      }
    }
    timer = setTimeout(() => (copy = 'idle'), SHOWN_MS);
  }
</script>

<!-- T3 Code's `MessageCopyButton` (fidelity 12 and 15): a 24 px quiet button with a 12 px icon, inert while the check
     shows, the check in the primary colour. It is not disabled, so a keyboard keeps its focus (accessibility differs). -->
<Tooltip text={showFailure ? 'Try again' : words}>
  <button type="button" class="copy" class:copied={copy === 'copied'} class:tint aria-label={words} aria-disabled={busy} onclick={(event) => void copyText(event.currentTarget)}>
    <CodeIcon name={copy === 'copied' ? 'check' : 'copy'} />
  </button>
</Tooltip>
<span class:hidden={!showFailure} class:failure={showFailure} role="status">{copy === 'idle' || copy === 'writing' ? '' : words}</span>

<style>
  .copy {
    display: inline-flex;
    align-items: center;
    scroll-margin-block: var(--space-1);
    justify-content: center;
    inline-size: var(--code-timeline-icon-slot, var(--space-6));
    block-size: var(--code-timeline-icon-slot, var(--space-6));
    padding: 0;
    border: none;
    border-radius: var(--radius-md);
    background: none;
    color: var(--code-quiet-text);
    cursor: pointer;
  }

  .copy :global(.code-icon) {
    inline-size: var(--code-timeline-icon-xs);
    block-size: var(--code-timeline-icon-xs);
  }

  .copy:hover:not([aria-disabled='true']) {
    background: var(--surface-hover);
    color: var(--text);
  }

  .copy:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: -2px;
  }

  .copied {
    cursor: default;
  }

  .copied.tint {
    color: var(--accent);
  }

  .failure {
    order: -1;
    align-self: center;
    margin-inline-end: var(--space-1);
    color: var(--status-down-text);
    font-size: var(--code-text-meta);
  }

  .hidden {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
</style>
