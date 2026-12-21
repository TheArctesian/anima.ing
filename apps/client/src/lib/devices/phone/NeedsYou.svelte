<script lang="ts">
  import { resolve } from '$app/paths';
  import { ago, programName } from '$lib/agent-threads/thread';
  import { press } from '$lib/motion/roles/press';
  import FailedJobs from './jobs/FailedJobs.svelte';
  import type { inbox } from './attention';

  const { items, now }: { items: ReturnType<typeof inbox>; now: number } = $props();
  let history = $state(false);
  const time = $derived(new Date(now));
</script>

{#if items.total > 0}
  <details>
    <summary>Needs you · {items.total}</summary>
    {#each items.threads as thread (thread.id)}
      <a href={resolve(`/code?thread=${encodeURIComponent(thread.id)}`)} {@attach press()}>
        <span>{thread.name} · {thread.program === 'codex' || thread.program === 'claude_code' ? programName(thread.program) : thread.program}</span>
        <small>{ago(new Date(thread.activityAt), time)}</small>
        <span class="reason">{thread.title || 'Open request'}</span>
      </a>
    {/each}
    {#each items.alerts as alert (alert.id)}
      <a href="{resolve('/devices')}/{encodeURIComponent(alert.deviceId)}" {@attach press()}>
        <span>{alert.name} · {alert.label}</span>
        {#if alert.at}<small>Checked {ago(new Date(alert.at), time)}</small>{/if}
        <span class="reason">{alert.check}</span>
      </a>
    {/each}
    {#each items.holds as hold (hold.deviceId)}
      <a href="{resolve('/devices')}/{encodeURIComponent(hold.deviceId)}" {@attach press()}>
        <span>{hold.name} · Work paused</span>
        <span class="reason">Jobs refused or lost · Paused until {new Date(hold.until).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}</span>
      </a>
    {/each}
  </details>
{/if}

<details class="history" bind:open={history}>
  <summary>Failed job history</summary>
  {#if history}<FailedJobs names={items.fleetNames} />{/if}
</details>

<style>
  details.history {
    background: none;
    font-size: var(--text-sm);
  }

  .history summary {
    color: var(--text-secondary);
  }

  details {
    margin-block: var(--space-2);
    border-radius: var(--radius-md);
    background: var(--status-degraded-wash);
  }

  summary {
    cursor: pointer;
    line-height: var(--target-min-touch);
    padding-inline: var(--space-3);
    color: var(--status-degraded-text);
    font-weight: var(--weight-medium);
  }

  a {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: var(--space-1) var(--space-2);
    padding: var(--space-3);
    color: inherit;
    text-decoration: none;
    min-block-size: var(--target-min-touch);
  }

  span {
    overflow-wrap: anywhere;
  }

  .reason, small {
    font-size: var(--text-sm);
    color: var(--text-secondary);
  }

  .reason {
    grid-column: 1 / -1;
  }
</style>
