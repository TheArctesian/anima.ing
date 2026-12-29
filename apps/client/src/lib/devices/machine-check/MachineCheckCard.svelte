<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import { agoText } from '$lib/sources/health';
  import type { MachineCheck, ReadMachineCheck } from './api';
  import { checkRows } from './rows';

  const { read, deviceId, now }: { read: ReadMachineCheck; deviceId: string; now: () => Date } = $props();

  /** The hub decides when a report is out of date, so the card asks it again. */
  const READ_EVERY = 60_000;

  type Shown = { kind: 'loading' | 'none' | 'unserved' } | { kind: 'failed'; message: string } | { kind: 'report'; report: MachineCheck; at: Date };
  let shown = $state<Shown>({ kind: 'loading' });

  $effect(() => {
    const id = deviceId;
    let current = true;
    const load = async () => {
      const result = await read(id);
      if (!current) return;
      // A failed read takes the report away: an old OK must not stay on the page.
      if (!result.ok) shown = result.error.code === 'unserved' ? { kind: 'unserved' } : { kind: 'failed', message: result.error.message };
      else shown = result.value === null ? { kind: 'none' } : { kind: 'report', report: result.value, at: now() };
    };
    shown = { kind: 'loading' };
    void load();
    const timer = setInterval(() => void load(), READ_EVERY);
    // A suspended app runs no timer, so what it shows on its return may be hours old.
    const returned = () => {
      if (document.visibilityState !== 'visible') return;
      if (shown.kind === 'report' && now().getTime() - shown.at.getTime() > READ_EVERY) shown = { kind: 'loading' };
      void load();
    };
    document.addEventListener('visibilitychange', returned);
    return () => {
      current = false;
      clearInterval(timer);
      document.removeEventListener('visibilitychange', returned);
    };
  });
</script>

<!-- What an Anima OS device found wrong with itself: names and states only, the reasons stay on the device (AOS-048). -->
{#if shown.kind !== 'unserved'}
  <section class="overview-card" aria-labelledby="overview-machine-check" aria-busy={shown.kind === 'loading'}>
    <h2 id="overview-machine-check" class="overview-card-title"><Icon name="carbon:information" />Machine check</h2>
    {#if shown.kind === 'report'}
      <p class="line">
        {shown.report.outOfDate ? 'Out of date. Last checked' : 'Checked'} {agoText(shown.report.checkedAt, shown.at)}.
      </p>
      <ul>
        {#each checkRows(shown.report) as row (row.id)}
          <li>
            <span>{row.title}</span>
            <span class="state {row.tone}">{row.words}</span>
            <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- a page of the web, not a route -->
            {#if row.help !== null}<a tabindex="0" href={row.help} target="_blank" rel="noreferrer" aria-label="Help for {row.title}">Help</a>{/if}
          </li>
        {/each}
      </ul>
      <p class="line">For the reasons, open Settings on this device, then Diagnostics & recovery.</p>
    {:else if shown.kind === 'none'}
      <p class="line">This device has sent no checks. It sends them soon after it starts, if its Anima OS is new enough.</p>
    {:else if shown.kind === 'failed'}
      <p class="line" role="status">The checks could not be read. {shown.message}</p>
    {/if}
  </section>
{/if}

<style>
  .line {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  ul {
    display: grid;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: var(--text-sm);
  }

  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto var(--space-10);
    gap: var(--space-3);
    align-items: baseline;
  }

  .good {
    color: var(--status-up-text);
  }

  .bad {
    color: var(--status-down-text);
    font-weight: var(--weight-medium);
  }

  .unsure {
    color: var(--status-warning-text);
  }

  a {
    color: var(--accent);
  }

  a:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }
</style>
