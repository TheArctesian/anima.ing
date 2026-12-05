<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { DiagramLayout } from './diagram';

  const { layout, source }: { layout: DiagramLayout | null; source: string } = $props();
  const id = $props.id();
  let zoom = $state(1);

  function label(text: string): string {
    const characters = Array.from(text);
    return characters.length > 22 ? `${characters.slice(0, 21).join('')}…` : text;
  }
</script>

{#if layout === null}
  <pre aria-label="Mermaid diagram source"><code>{source}</code></pre>
{:else}
  <figure aria-label="Dependency diagram">
    <div class="controls" role="group" aria-label="Diagram zoom">
      <FormButton size="sm" aria-label="Zoom out" disabled={zoom <= 0.5} onclick={() => { zoom -= 0.25; }}>−</FormButton>
      <FormButton size="sm" aria-label="Reset zoom" onclick={() => { zoom = 1; }}>{Math.round(zoom * 100)}%</FormButton>
      <FormButton size="sm" aria-label="Zoom in" disabled={zoom >= 2} onclick={() => { zoom += 0.25; }}>+</FormButton>
    </div>
    <!-- svelte-ignore a11y_no_noninteractive_tabindex (The scroll region takes focus for keyboard panning.) -->
    <div class="viewport" role="region" aria-label="Scrollable dependency diagram" tabindex="0">
      <svg role="img" aria-labelledby="{id}-title" aria-describedby="{id}-desc" viewBox="0 0 {layout.width} {layout.height}" width={layout.width * zoom} height={layout.height * zoom}>
        <title id="{id}-title">Dependency diagram</title>
        <desc id="{id}-desc">{layout.description}</desc>
        <defs><marker id="{id}-arrow" markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto">
          <path class="head" d="M0 0 L8 4 L0 8 Z" />
        </marker></defs>
        {#each layout.edges as edge, index (index)}
          <path class="edge" class:dashed={edge.dashed} d={edge.path} marker-end="url(#{id}-arrow)" />
          {#if edge.label !== ''}<text class="edge-label" x={edge.x} y={edge.y - 8}>{label(edge.label)}</text>{/if}
        {/each}
        {#each layout.nodes as node (node.id)}
          <g>
            <title>{node.label}</title>
            <rect x={node.x} y={node.y} width={layout.nodeWidth} height={layout.nodeHeight} rx="8" />
            <text x={node.x + layout.nodeWidth / 2} y={node.y + layout.nodeHeight / 2} dominant-baseline="central">{label(node.label)}</text>
          </g>
        {/each}
      </svg>
    </div>
    <details><summary>Diagram source</summary><pre><code>{source}</code></pre></details>
  </figure>
{/if}

<style>
  figure {
    display: grid;
    gap: var(--space-2);
    min-inline-size: 0;
    margin: 0;
  }

  .controls {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-1);
  }

  .viewport {
    overflow: auto;
    min-inline-size: 0;
    max-block-size: calc(var(--space-16) * 5);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-base);
  }

  svg {
    display: block;
    max-inline-size: none;
  }

  rect {
    fill: var(--surface-raised);
    stroke: var(--border-strong);
  }

  .edge {
    fill: none;
    stroke: var(--text-secondary);
    stroke-width: var(--border-focus);
  }

  .edge.dashed {
    stroke-dasharray: var(--space-2) var(--space-1);
  }

  .head {
    fill: var(--text-secondary);
  }

  text {
    fill: var(--text);
    font-size: var(--text-sm);
    text-anchor: middle;
  }

  .edge-label {
    stroke: var(--surface-base);
    stroke-width: var(--border-focus);
    font-size: var(--text-xs);
    paint-order: stroke fill;
  }

  pre {
    overflow: auto;
    max-inline-size: 100%;
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
</style>
