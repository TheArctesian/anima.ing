<script lang="ts">
  import type { CatalogueEntry } from '../api';
  import { portName, requirements } from '../plan/requirements';

  const { entry }: { entry: CatalogueEntry } = $props();
  const recipe = $derived(requirements(entry.composeFile));
</script>

<section aria-label="Recipe requirements">
  <h3>Recipe</h3>
  {#if recipe}
    <dl>
      <dt>Published ports</dt><dd>{recipe.publishedPorts.map(portName).join(', ') || 'None listed'}</dd>
      <dt>Named volumes</dt><dd>{recipe.volumes.join(', ') || 'None listed'}</dd>
      <dt>Bind mounts</dt><dd>{recipe.bindMountCount}</dd>
    </dl>
  {:else}
    <p>Port and storage requirements unavailable.</p>
  {/if}
</section>

<style>
  section {
    padding-block-start: var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    font-size: var(--text-sm);
  }
  h3 { margin: 0; font-size: var(--text-md); font-weight: var(--weight-medium); }
  dl {
    display: grid;
    max-inline-size: 34rem;
    grid-template-columns: minmax(0, 1fr) minmax(0, 2fr);
    gap: var(--space-2);
    margin: var(--space-3) 0 0;
    overflow-wrap: anywhere;
  }
  dt, p { color: var(--text-secondary); }
  dd { margin: 0; text-align: end; font-variant-numeric: tabular-nums; }

  @container (width < 19rem) {
    dl { grid-template-columns: minmax(0, 1fr); gap: var(--space-1); }
    dd { text-align: start; }
    dd + dt { margin-block-start: var(--space-2); }
  }
</style>
