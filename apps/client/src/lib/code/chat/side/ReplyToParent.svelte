<script lang="ts">
  import { onMount } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';

  interface Props {
    title: string;
    text: string;
    current: boolean;
    problem: string | null;
    onCancel: () => void;
    onConfirm: () => void;
  }

  const { title, text, current, problem, onCancel, onConfirm }: Props = $props();
  let heading: HTMLHeadingElement;
  let preview: HTMLElement;
  onMount(() => heading.focus());

  // Disabling the focused confirmation can drop keyboard focus onto the document.
  $effect.pre(() => {
    if (!current && preview?.querySelector('[data-confirm-reply]:focus')) {
      preview.querySelector<HTMLButtonElement>('[data-cancel-reply]')?.focus();
    }
  });

  // In stacked panes the new alert can push the focused retry button below the fold.
  $effect(() => {
    if (problem !== null) preview.scrollTop = preview.scrollHeight;
  });
</script>

<section aria-label="Reply preview" bind:this={preview}>
  <div class="source">
    <h3 tabindex="-1" bind:this={heading}>Reply preview</h3>
    {#if current}<p>{title}</p>{/if}
  </div>
  {#if current}
    <blockquote><pre>{text}</pre></blockquote>
  {:else}
    <p role="status">This reply is no longer available.</p>
  {/if}
  {#if problem !== null}<p role="alert">{problem}</p>{/if}
  <div class="actions">
    <FormButton data-cancel-reply size="sm" onclick={onCancel}>Cancel</FormButton>
    <FormButton data-confirm-reply size="sm" tone="primary" disabled={!current} onclick={onConfirm}>Add to parent draft</FormButton>
  </div>
</section>

<style>
  section {
    container: reply-preview / size;
    box-sizing: border-box;
    block-size: 100%;
    overflow: auto;
    scroll-padding-block: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    font-size: var(--code-text-meta);
  }

  h3, p, blockquote {
    margin: 0 0 var(--space-2);
    overflow-wrap: anywhere;
  }

  h3 {
    font-size: var(--code-text-body);
    font-weight: var(--weight-medium);
  }

  h3:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-thin);
    border-radius: var(--radius-control);
  }

  blockquote {
    padding-inline-start: var(--space-2);
    border-inline-start: var(--border-thin) solid var(--border-subtle);
  }

  pre {
    margin: 0;
    font: inherit;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  /* In a short stacked pane, share the title row so the actions fit before Tab. */
  @container reply-preview (block-size < 8rem) and (inline-size >= 24rem) {
    .source {
      display: flex;
      align-items: baseline;
      gap: var(--space-3);
    }
    h3 { flex: none; }
    h3, p, blockquote { margin-block-end: var(--space-1); }
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>
