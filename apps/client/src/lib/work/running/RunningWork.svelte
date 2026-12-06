<script lang="ts">
  import type { Hub } from '$lib/hub/hub';
  import Running from '$lib/nav/running/Running.svelte';
  import RunningRow from '$lib/nav/running/RunningRow.svelte';
  import { runningWork } from './running';
  import { watchRunningWork } from './running.svelte';

  interface Props {
    hub: Hub;
    /** The time the rows' durations are measured against. */
    now: Date;
    /** The bar shows icons only, so each row's words are its tooltip (UI-015). */
    iconOnly?: boolean;
  }

  const { hub, now, iconOnly = false }: Props = $props();
  // The hub is one for the window's life (the root layout provides it once).
  // svelte-ignore state_referenced_locally
  const work = watchRunningWork(hub);
  $effect(work.start);
  const shown = $derived(runningWork(work.jobs, now));
</script>

<!-- Running now (PRO-026, task W6 of projects-and-builds-plan.md): each work item that waits or runs; nothing takes no room. -->
{#if shown.rows.length > 0}
  <Running>
    {#each shown.rows as row (row.id)}
      <RunningRow href={row.href} icon={row.icon} label={row.label} detail={row.detail} live={row.live} tooltip={row.placement} {iconOnly} />
    {/each}
    {#if shown.more > 0}<p class="more">{shown.more} more</p>{/if}
  </Running>
{/if}

<style>
  .more {
    margin: 0;
    padding: 0 var(--space-3);
    color: var(--text-tertiary);
    font-size: var(--text-xs);
  }

  :global(:root[data-nav='icons']) .more {
    padding: 0;
    text-align: center;
  }
</style>
