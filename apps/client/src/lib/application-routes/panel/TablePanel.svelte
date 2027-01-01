<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    title: string;
    /** The list that this panel was opened from. */
    from?: { readonly label: string; readonly open: () => void };
    /** The panel takes the height of the window, so a short list leaves no empty page below it. */
    fill?: boolean;
    actions?: Snippet;
    foot?: Snippet;
    children: Snippet;
  }

  const { title, from, fill = false, actions, foot, children }: Props = $props();
  const id = $props.id();
</script>

<section class="panel" class:fill aria-labelledby={id}>
  <div class="head">
    <h2 {id}>
      {#if from}<button type="button" onclick={from.open}>{from.label}</button><span aria-hidden="true">/</span>{/if}{title}
    </h2>
    {#if actions}<div class="actions">{@render actions()}</div>{/if}
  </div>
  {@render children()}
  {#if foot}<div class="foot">{@render foot()}</div>{/if}
</section>

<style>
  .panel {
    container: route-panel / inline-size;
    isolation: isolate;
    display: flex;
    flex-direction: column;
    min-inline-size: 0;
    border: var(--border-thin) solid var(--border-subtle);
    border-block-start: var(--border-focus) solid var(--accent);
    border-radius: var(--radius-control);
    background: var(--surface-raised);
    font-size: var(--text-sm);
  }

  .head,
  .foot,
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
  }

  .head { padding: var(--space-3) var(--space-4); }

  h2 {
    margin: 0;
    font-size: var(--text-lg);
    font-weight: var(--weight-medium);
    line-height: var(--leading-tight);
    overflow-wrap: anywhere;
  }

  h2 span { margin-inline: var(--space-2); color: var(--text-tertiary); }

  h2 button {
    padding: 0;
    border: 0;
    background: none;
    color: var(--text-secondary);
    font: inherit;
    cursor: pointer;
  }

  h2 button:hover { color: var(--text); }

  h2 button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  .actions { flex: 1 1 auto; justify-content: flex-end; }

  .foot {
    margin-block-start: auto;
    padding: var(--space-3) var(--space-4);
    color: var(--text-secondary);
  }

  .panel :global(table) {
    inline-size: 100%;
    border-collapse: collapse;
    text-align: start;
  }

  .panel :global(thead tr > *) {
    padding: var(--space-2) var(--space-3);
    border-block: var(--border-thin) solid var(--border-subtle);
    background: var(--surface-sunken);
    color: var(--text-secondary);
    font-weight: var(--weight-regular);
    text-align: start;
    white-space: nowrap;
  }

  .panel :global(td) {
    padding: var(--space-3);
    border-block-end: var(--border-thin) solid var(--border-subtle);
  }

  .panel :global(:is(th, td):first-child) { padding-inline-start: var(--space-4); }
  .panel :global(tbody tr) { position: relative; }
  .panel :global(tbody tr:has(.source):hover) { background: var(--surface-hover); }
  .panel :global(tbody tr:has([aria-pressed='true'])) { background: var(--surface-selected); }

  .panel :global(td small) {
    display: block;
    margin-block-start: var(--space-1);
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .panel :global(.mark) { inline-size: 1px; padding-inline-end: 0; }

  .panel :global(.mark > span) {
    display: grid;
    place-items: center;
    inline-size: calc(var(--space-8) + var(--space-1));
    aspect-ratio: 1;
    border-radius: var(--radius-control);
    background: var(--accent-tint);
    color: var(--accent);
    font-weight: var(--weight-medium);
  }

  .panel :global(.menu) { inline-size: 1px; text-align: end; }
  .panel :global(.to) { min-inline-size: calc(var(--space-16) * 2.75); }
  .panel :global(.value small) { font-family: var(--font-ui); }
  .panel :global(.value) { font-family: var(--font-mono); overflow-wrap: anywhere; }

  .panel :global(:is(button.source, span.source)) {
    padding: var(--space-1) var(--space-2);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-sunken);
    color: var(--text);
    font: inherit;
    font-family: var(--font-mono);
    text-align: start;
    max-inline-size: calc(var(--space-16) * 5.5);
    overflow-wrap: break-word;
  }

  .panel :global(button.source) { cursor: pointer; }

  /* The whole row opens what its name opens. The menu stays above this. */
  .panel :global(button.source::after) { content: ''; position: absolute; inset: 0; }
  .panel :global(button.source:focus-visible) { outline: none; }

  .panel :global(button.source:focus-visible::after) {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(var(--border-focus) * -1);
  }

  .fill { flex: 1 0 auto; }

  @container route-panel (max-width: 56rem) {
    .panel :global(.wide) { display: none; }
  }

  /* A phone, or a list beside the details: each row is a small card with the name and the status first. */
  @container route-panel (max-width: 48rem) {
    .actions:has(> :global(.tools)) { display: contents; }
    .panel :global(:is(thead, .mark, .plain)) { display: none; }

    .panel :global(tbody tr) {
      display: grid;
      grid-template-columns: minmax(0, 1fr) auto auto;
      align-items: center;
      gap: var(--space-1) var(--space-2);
      padding: var(--space-3);
      border-block-end: var(--border-thin) solid var(--border-subtle);
    }

    .panel :global(tbody tr:first-child) { border-block-start: var(--border-thin) solid var(--border-subtle); }
    .panel :global(tbody td) { padding: 0; border: 0; }
    .panel :global(.name small) { display: none; }
    .panel :global(.source) { max-inline-size: 100%; }
    .panel :global(td.to) { grid-area: 2 / 1; color: var(--text-secondary); }
    .panel :global(td.status) { display: contents; }
    .panel :global(td.status > :first-child) { grid-area: 1 / 2; }
    .panel :global(td.status > small) { grid-area: 3 / 1 / 3 / 3; margin: 0; }
    .panel :global(td.attention) { grid-area: 4 / 1 / 4 / 3; }
    .panel :global(td.attention small) { display: none; }
    .panel :global(td.menu) { grid-area: 1 / 3 / 3 / 3; inline-size: auto; }
  }

  @container route-panel (max-width: 38rem) {
    .head { padding: var(--space-3); }
    .actions { justify-content: flex-start; }
  }
</style>
