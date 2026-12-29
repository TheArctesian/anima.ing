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
  <h3 tabindex="-1" bind:this={heading}>Reply preview</h3>
  {#if current}
    <p>{title}</p>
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

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>
