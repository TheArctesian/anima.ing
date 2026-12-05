<script lang="ts">
  import CodeIcon from '../../icons/CodeIcon.svelte';

  const { busy, starting, problem, onclick }: { busy: boolean; starting: boolean; problem?: string | undefined; onclick: () => void } = $props();
</script>

<div class="action">
  <button type="button" aria-label={starting ? 'Starting Side Chat' : 'Side Chat from this turn'} aria-disabled={busy} {onclick}>
    <CodeIcon name="git-fork" />{starting ? 'Starting Side Chat…' : 'Side Chat'}
  </button>
  {#if problem !== undefined}<p role="alert">{problem}</p>{/if}
</div>

<style>
  .action {
    padding-block-end: var(--code-timeline-row-gap);
    font-size: var(--code-text-meta);
  }

  button {
    display: inline-flex;
    gap: var(--space-1);
    align-items: center;
    min-block-size: var(--control-sm);
    padding-inline: var(--space-2);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-base);
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
  }

  button[aria-disabled='true'] {
    color: var(--code-quiet-text);
    cursor: default;
  }

  p {
    margin: var(--space-1) 0 0;
    color: var(--status-down-text);
  }
</style>
