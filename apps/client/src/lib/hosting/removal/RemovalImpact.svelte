<script lang="ts">
  import type { RemovalPlan } from './plan';

  const { plan, loading }: { plan: RemovalPlan | null; loading: boolean } = $props();
</script>

<dl aria-label="Removal impact">
  <div>
    <dt>Removal scope</dt>
    <dd>Containers, project networks and private application files, including any stored Compose revision.</dd>
    {#if plan !== null}
      <dd><ul class="members">
        {#each plan.containers as member (member.id)}
          <li>
            {member.name ?? 'Container'} <code title={member.id}>{member.id.slice(0, 12)}</code>
            {#if member.observedImage !== null}<span class="image">{member.observedImage}</span>{/if}
          </li>
        {:else}
          <li>No matching containers were reported.</li>
        {/each}
      </ul></dd>
    {:else}
      <dd>{loading ? 'Reading observed containers.' : 'Exact container membership is unavailable.'}</dd>
    {/if}
  </div>
  <div>
    <dt>Referenced routes</dt>
    {#if plan !== null && plan.routeReferences.length > 0}
      <dd><ul>{#each plan.routeReferences as route (route.id)}<li>{route.name} <code title={route.id}>{route.id}</code></li>{/each}</ul></dd>
    {/if}
    {#if plan?.routeRead === 'observed' && plan.routeReferences.length === 0}
      <dd>None returned for this application and machine.</dd>
    {:else if plan?.routeRead === 'scope_mismatch'}
      <dd>The Hub also returned a different target. This route list is incomplete.</dd>
    {:else if plan?.routeRead !== 'observed'}
      <dd>{loading ? 'Reading route references.' : 'Route references are unavailable.'}</dd>
    {/if}
  </div>
  <div>
    <dt>Kept by default</dt>
    <dd>Removal does not request deletion of managed volumes, bind data or images unless selected below. Exact purge ownership is unknown.</dd>
  </div>
</dl>

<style>
  dl {
    display: grid;
    gap: var(--space-3);
    margin: 0 0 var(--space-3);
    font-size: var(--text-sm);
  }

  dt {
    font-weight: var(--weight-medium);
    margin-block-end: var(--space-1);
  }

  dd { color: var(--text-secondary); }
  dd, ul { margin: 0; }
  ul { list-style: none; padding: 0; }
  li { overflow-wrap: anywhere; color: var(--text); }
  .members {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 14rem), 1fr));
    gap: var(--space-2) var(--space-4);
    margin-block-start: var(--space-2);
  }
  code, .image { font-size: var(--text-xs); color: var(--text-secondary); }
  .image { display: block; }
</style>
