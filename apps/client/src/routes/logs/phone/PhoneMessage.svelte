<script lang="ts">
  const { text }: { text: string } = $props();
  const id = $props.id();
  let expanded = $state(false);
  let clipped = $state(false);

  // Keep short entries out of the tab order. Measure the actual two-line preview
  // again after a change in available width, typeface or text size.
  function measure(node: HTMLElement) {
    const check = () => {
      if (!expanded && node.clientWidth) clipped = node.scrollHeight > node.clientHeight + 1;
    };
    const observer = new ResizeObserver(check);
    observer.observe(node);
    return () => observer.disconnect();
  }
</script>

<div class="event-message">
  {#if clipped}
    <button type="button" tabindex="0" aria-expanded={expanded} aria-labelledby="{id}-action" aria-describedby="{id}-text" onclick={() => { expanded = !expanded; }}
      onkeydown={event => {
        if (event.key !== 'Escape' || !expanded) return;
        event.preventDefault();
        event.stopPropagation();
        expanded = false;
      }}>
      <span id="{id}-text" class:preview={!expanded} {@attach measure}>{text}</span>
      <span class="action" id="{id}-action">{expanded ? 'Show less' : 'Show more'}</span>
    </button>
  {:else}
    <span class="preview" {@attach measure}>{text}</span>
  {/if}
</div>

<style>
  .event-message {
    grid-column: 2 / -1;
    min-inline-size: 0;
    color: var(--text);
    font-family: var(--font-mono);
    font-size: var(--text-sm);
    line-height: var(--leading-normal);
    overflow-wrap: anywhere;
  }
  @container phone-events (width < 19rem) {
    .event-message { grid-column: 1 / -1; }
  }
  button {
    display: block;
    inline-size: 100%;
    min-block-size: var(--target-min-touch);
    padding: 0;
    border: none;
    color: inherit;
    background: transparent;
    font: inherit;
    text-align: start;
    cursor: pointer;
    overflow-wrap: anywhere;
  }
  button:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }
  .preview {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }
  .action {
    display: block;
    padding-block-end: var(--space-1);
    color: var(--accent);
    font-family: var(--font-ui);
    font-weight: var(--weight-medium);
  }
</style>
