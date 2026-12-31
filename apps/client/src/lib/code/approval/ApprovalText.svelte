<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import SourceCode from '../syntax/SourceCode.svelte';
  import { approvalPreview, visibleApprovalText } from './approval';

  const { label, text, patch = false }: { label: string; text: string; patch?: boolean } = $props();
  const id = $props.id();
  const normalized = $derived(text.replace(/\r\n?/gu, '\n'));
  const preview = $derived(approvalPreview(normalized));
  let openText = $state<string | null>(null);
  const expanded = $derived(openText === normalized);
  const visible = $derived(visibleApprovalText(expanded || preview === normalized ? normalized : preview + '…'));
  const SCROLL_STEP = 40;

  function onkeydown(event: KeyboardEvent & { currentTarget: HTMLElement }): void {
    const scroll = event.currentTarget;
    if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
    if ((event.key !== 'ArrowDown' && event.key !== 'ArrowUp') || scroll.scrollHeight <= scroll.clientHeight) return;
    event.preventDefault();
    scroll.scrollBy({ top: event.key === 'ArrowUp' ? -SCROLL_STEP : SCROLL_STEP, behavior: 'instant' });
  }
</script>

<div class="detail">
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (the focused detail scrolls with the arrow keys) -->
  <code {id} class:preview={patch} tabindex="0" role="group" aria-label={label} data-own-keys {onkeydown}>{#if patch}<SourceCode text={visible} language="diff" />{:else}{visible}{/if}</code>
  {#if preview !== normalized}
    <FormButton size="sm" tone="ghost" aria-controls={id} aria-expanded={expanded} onclick={() => (openText = expanded ? null : normalized)}>{expanded ? 'Show less' : 'Show more'}</FormButton>
  {/if}
</div>

<style>
  .detail {
    display: grid;
    flex: 1;
    min-inline-size: 0;
    gap: var(--space-1);
    justify-items: start;
  }

  code {
    display: block;
    box-sizing: border-box;
    inline-size: 100%;
    min-inline-size: 0;
    max-block-size: var(--code-detail-max);
    overflow-y: auto;
    font-family: var(--font-mono);
    font-size: var(--code-text-meta);
    line-height: 1.25rem;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    scrollbar-width: thin;
    user-select: text;
  }

  code.preview { background: var(--surface-sunken); }

  code:focus-visible {
    border-radius: var(--radius-sm);
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }
</style>
