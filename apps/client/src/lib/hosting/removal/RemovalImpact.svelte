<script lang="ts">
  import type { RemovalPlan } from './plan';

  const { plan, loading }: { plan: RemovalPlan | null; loading: boolean } = $props();
</script>

<dl aria-label="Removal impact">
  <div>
    <dt>Containers and networks</dt>
    <dd>The application's containers, project networks and application files are removed.</dd>
    {#if plan !== null}
      <dd><ul>
        {#each plan.containers as member (member.id)}
          <li>
            {member.name ?? 'Container'} <code title={member.id}>{member.id.slice(0, 12)}</code>
            {#if member.observedImage !== null}<span class="image">{member.observedImage}</span>{/if}
          </li>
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
    <dt>Volumes, bind data and images</dt>
    <dd>Volumes, bind data, retained copies and images stay by default. Exact purge ownership is unknown.</dd>
  </div>
</dl>

<style>
  dl {
    display: grid;
    gap: var(--space-3);
    margin: 0 0 var(--space-3);
    font-size: var(--text-sm);
  }

  dt { font-weight: var(--font-weight-medium); }
  dd, li { color: var(--text-secondary); }
  dd, ul { margin: 0; }
  ul { padding-inline-start: var(--space-4); }
  li { overflow-wrap: anywhere; }
  .image { display: block; }
</style>
