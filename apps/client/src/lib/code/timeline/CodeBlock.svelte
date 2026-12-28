<script lang="ts">
  import { isPatch } from '../syntax/patch';
  import SourceCode from '$lib/code/syntax/SourceCode.svelte';
  import CodeIcon from '../icons/CodeIcon.svelte';
  import Tooltip from '../kit/Tooltip.svelte';
  import CopyButton from './meta/CopyButton.svelte';

  interface Props {
    /** The language of the fence ("ts"); empty for a fence with none. */
    language: string;
    position: number;
    /** Text of a session. It is not trusted: it is drawn as text. */
    text: string;
    /** The reply still streams: Copy is not offered yet (A.5). */
    streaming?: boolean;
  }

  const { language, position, text, streaming = false }: Props = $props();
  const label = $derived(language || (isPatch(text, language) ? 'diff' : ''));
  const descriptionId = $props.id();
  let wrap = $state(false);
  const wrapWords = $derived(wrap ? 'Disable line wrap' : 'Wrap lines');

  // Like the Markdown table, pan explicitly because WebKit can leave focused code stationary.
  const PAN_STEP = 40;

  function onkeydown(event: KeyboardEvent & { currentTarget: HTMLPreElement }): void {
    const code = event.currentTarget;
    if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey || code.scrollWidth <= code.clientWidth) return;
    if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
    event.preventDefault();
    code.scrollBy({ left: event.key === 'ArrowLeft' ? -PAN_STEP : PAN_STEP, behavior: 'instant' });
  }
</script>

<!-- A fenced code block (03 section A.4.1): the language on the left, Wrap and Copy on the right, then the code. -->
<div class="block">
  <span hidden id={descriptionId}>Block {position}{label ? `, ${label}` : ''}</span>
  <div class="head">
    {#if label}<span class="language">{label}</span>{/if}
    <div class="actions" role="group" aria-label="Code block actions" aria-describedby={descriptionId}>
      <!-- Fidelity 15: 24 px buttons with 12 px icons; the tooltip says what a press does, the name and the pressed state say the setting. -->
      <Tooltip text={wrapWords}>
        <button type="button" class="wrap-button" aria-label="Wrap lines" aria-pressed={wrap} onclick={() => (wrap = !wrap)}><CodeIcon name="wrap-text" /></button>
      </Tooltip>
      {#if !streaming}<CopyButton {text} label="Copy code" tint={false} inlineFailure />{/if}
    </div>
  </div>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (the focused code area accepts arrow keys to pan long lines) -->
  <pre class:wrap tabindex="0" role="group" aria-label="Code" aria-describedby={descriptionId} data-own-keys {onkeydown}><code><SourceCode {text} {language} {streaming} /></code></pre>
</div>

<style>
  .wrap-button {
    display: inline-flex;
    align-items: center;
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

  .wrap-button :global(.code-icon) {
    inline-size: var(--code-timeline-icon-xs);
    block-size: var(--code-timeline-icon-xs);
  }

  .wrap-button:hover,
  .wrap-button[aria-pressed='true'] {
    background: var(--surface-hover);
    color: var(--text);
  }

  .wrap-button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: -2px;
  }

  .block {
    margin-block: var(--code-timeline-block-gap);
    overflow: hidden;
    border: var(--border-thin) solid var(--code-line);
    border-radius: var(--radius-panel);
    background: var(--surface-sunken);
    direction: ltr;
    line-height: 1.625;
  }

  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    padding: var(--space-1) var(--space-2) var(--space-1) var(--code-timeline-code-pad-inline);
    background: var(--surface-raised);
    border-block-end: var(--border-thin) solid var(--code-line);
    color: var(--code-quiet-text);
    user-select: none;
  }

  .language {
    /* Keep a short label like “diff” readable when the clipboard error wraps. */
    min-inline-size: min(2em, 25%);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: var(--weight-medium);
    font-size: var(--code-text-meta);
  }

  .actions {
    display: flex;
    align-items: center;
    gap: 2px;
    margin-inline-start: auto;
  }

  @media (width < 40rem) {
    .head { padding-inline: var(--space-1); gap: var(--space-1); }
  }

  @media (any-pointer: coarse), (width < 40rem) {
    .actions { --code-timeline-icon-slot: var(--target-min-touch); }
  }
  code { font: inherit; }

  pre {
    margin: 0;
    padding: var(--code-timeline-code-pad-block) var(--code-timeline-code-pad-inline);
    overflow-x: auto;
    color: var(--text);
    font-family: var(--font-mono);
    font-size: var(--code-timeline-code-text);
    scrollbar-width: thin;
  }

  pre:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: -2px;
  }

  pre.wrap {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
</style>
