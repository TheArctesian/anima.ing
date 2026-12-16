<script lang="ts">
  import type { Plan } from './api';
  import { label } from './values';

  const { plan }: { plan: Plan } = $props();
</script>

<div class="details">
  <dl aria-label="Reviewed target">
    <dt>Recipe revision</dt><dd><code>{plan.recipeRevision}</code></dd>
    <dt>Machine</dt><dd>{plan.deviceName}<code class="identity">{plan.deviceId}</code></dd>
    <dt>Plan digest</dt><dd><code>{plan.digest}</code></dd>
  </dl>
  <ul aria-label="Reviewed settings">
    {#each plan.effective as slot (slot.slot)}
      <li>
        <strong>{slot.label}</strong>
        <div><span>Shipped default</span><code>{label(slot.default)}</code></div>
        <div><span>Effective</span><code>{label(slot.effective)}</code></div>
      </li>
    {/each}
  </ul>
  <details>
    <summary>Image digests</summary>
    {#each plan.imageDigests as digest (digest)}<code class="identity">{digest}</code>{/each}
  </details>
</div>

<style>
  .details, ul, li > div {
    display: grid;
    gap: var(--space-2);
  }

  .details {
    container-type: inline-size;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  dl, ul {
    margin: 0;
  }

  dl {
    display: grid;
    grid-template-columns: minmax(7rem, 1fr) minmax(0, 3fr);
    gap: var(--space-2) var(--space-4);
  }

  dt, li span {
    font-size: var(--text-sm);
    color: var(--text-secondary);
  }

  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }

  code {
    overflow-wrap: anywhere;
    font-size: var(--text-sm);
  }

  .identity {
    display: block;
    color: var(--text-secondary);
  }

  ul {
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) repeat(2, minmax(0, 1.3fr));
    gap: var(--space-3);
    padding-block: var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  li > div:last-child { color: var(--text); font-weight: var(--weight-medium); }

  li > div {
    gap: var(--space-1);
  }

  summary {
    cursor: pointer;
  }

  @container (max-width: 36rem) {
    dl {
      grid-template-columns: minmax(0, 1fr);
      gap: var(--space-1);
    }

    li {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }

    li strong {
      grid-column: 1 / -1;
    }
  }
</style>
