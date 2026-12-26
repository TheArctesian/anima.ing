<script lang="ts">
  import { resolve } from '$app/paths';
  import { ago, isProgram, programName } from '$lib/agent-threads/thread';
  import { press } from '$lib/motion/roles/press';
  import FailedJobs from './jobs/FailedJobs.svelte';
  import type { inbox } from './attention';

  const { items, now, historyReady }: { items: ReturnType<typeof inbox>; now: number; historyReady: boolean } = $props();
  let history = $state(false);
  const time = $derived(new Date(now));

  function revealRequest(event: FocusEvent): void {
    const control = event.target;
    if (!(control instanceof HTMLAnchorElement || control instanceof HTMLButtonElement)) return;
    requestAnimationFrame(() => {
      if (control.matches(':focus-visible')) control.scrollIntoView({ block: 'nearest', behavior: 'instant' });
    });
  }
</script>

{#if items.total > 0}
  <!-- NAV-005: include the disclosure and its links in WebKit keyboard navigation. -->
  <details onfocusin={revealRequest}>
    <summary tabindex="0"><span>Needs you · {items.total}</span></summary>
    {#each items.threads as thread (thread.id)}
      <a tabindex="0" href={resolve(`/code?thread=${encodeURIComponent(thread.id)}`)} {@attach press()}>
        <span>{thread.name} · {isProgram(thread.program) ? programName(thread.program) : thread.program}</span>
        <small>{ago(new Date(thread.activityAt), time)}</small>
        <span class="reason">{thread.title || 'Open request'}</span>
      </a>
    {/each}
    {#each items.alerts as alert (alert.id)}
      <a tabindex="0" href="{resolve('/devices')}/{encodeURIComponent(alert.deviceId)}" {@attach press()}>
        <span>{alert.name} · {alert.label}</span>
        {#if alert.at}<small>Checked {ago(new Date(alert.at), time)}</small>{/if}
        <span class="reason">{alert.check}</span>
      </a>
    {/each}
    {#each items.holds as hold (hold.deviceId)}
      <a tabindex="0" href="{resolve('/devices')}/{encodeURIComponent(hold.deviceId)}" {@attach press()}>
        <span>{hold.name} · Work paused</span>
        <span class="reason">Jobs refused or lost · Paused until {new Date(hold.until).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}</span>
      </a>
    {/each}
  </details>
{/if}

<!-- Keep active requests available immediately. History waits for the first filter row or list error. -->
<details class="history" hidden={!historyReady} bind:open={history} onfocusin={revealRequest}>
  <summary tabindex="0"><span>Failed job history</span></summary>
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

  /* Align the indicator separately from the text line box across WebKit ports. */
  summary::-webkit-details-marker { display: none; }

  summary::before {
    content: '';
    flex: none;
    inline-size: 0.38em;
    block-size: 0.38em;
    border-block-start: var(--border-focus) solid;
    border-inline-end: var(--border-focus) solid;
    transform: rotate(45deg);
  }

  details[open] > summary::before { transform: rotate(135deg); }

  summary {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    list-style: none;
    cursor: pointer;
    line-height: var(--target-min-touch);
    font-size: var(--text-sm);
    padding-inline: min(var(--space-2), 2vw);
    text-wrap: balance;
    color: var(--status-degraded-text);
    font-weight: var(--weight-medium);
  }

  a {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: var(--space-1) var(--space-2);
    padding: var(--space-3) min(var(--space-3), 4vw);
    color: inherit;
    text-decoration: none;
    /* Firefox can scroll a focused request behind the fixed phone bar. */
    scroll-margin-block-end: calc(var(--phone-bar-block-size) + var(--space-2));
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
