<script lang="ts">
  interface Props {
    words: string;
    /** 0 to 1. */
    part: number;
  }

  const { words, part }: Props = $props();
</script>

<div class="download">
  <span role="status">{words}</span>
  <span class="track" aria-hidden="true"><span style:scale="{String(part)} 1"></span></span>
</div>

<style>
  .download {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    font-variant-numeric: tabular-nums;
  }

  .track {
    overflow: hidden;
    block-size: var(--space-1);
    border-radius: var(--radius-pill);
    background: var(--border-subtle);
  }

  .track span {
    display: block;
    block-size: 100%;
    background: var(--accent);
    transform-origin: left;
  }
</style>
