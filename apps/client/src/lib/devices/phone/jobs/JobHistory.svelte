<script lang="ts">
  import FailedJobs from './FailedJobs.svelte';

  const { names, historyReady }: { names: ReadonlyMap<string, string>; historyReady: boolean } = $props();
  let history = $state(false);

  function revealJob(event: FocusEvent): void {
    const control = event.target;
    if (!(control instanceof HTMLAnchorElement || control instanceof HTMLButtonElement)) return;
    requestAnimationFrame(() => {
      if (control.matches(':focus-visible')) control.scrollIntoView({ block: 'nearest', behavior: 'instant' });
    });
  }
</script>

<details class="history" hidden={!historyReady} bind:open={history} onfocusin={revealJob}>
  <summary tabindex="0"><span>Failed job history</span></summary>
  {#if history}<FailedJobs {names} />{/if}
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
    font-weight: var(--weight-medium);
  }

  span { overflow-wrap: anywhere; }
</style>
