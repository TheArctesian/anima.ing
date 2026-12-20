<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import { elapsed, type InstallRow } from './installs';

  /** HSE-025: each install that runs on a machine, at the top of its group, in the form of a pull of a model. */
  interface Props {
    rows: readonly InstallRow[];
    /** The step lines of each install whose log is open, by apply ID. */
    logs: Readonly<Record<string, string>>;
    onlog: (applyId: string) => void;
    ondismiss: (applyId: string) => void;
    /** HOST-070: cancels an install that waits or pulls; absent hides Cancel. */
    oncancel?: (applyId: string) => void;
  }

  const { rows, logs, onlog, ondismiss, oncancel }: Props = $props();

  /** HOST-071: the time since each install was queued counts while one runs. */
  let now = $state(Date.now());
  $effect(() => {
    if (rows.every((row) => row.ended)) return;
    now = Date.now();
    const timer = setInterval(() => { now = Date.now(); }, 1000);
    return () => { clearInterval(timer); };
  });
</script>

{#each rows as row (row.key)}
  <tr class="install" class:wash={row.step === 'Failed'} aria-busy={!row.ended}>
    <th scope="row">{row.name} <span class="sub">Install from Anima</span></th>
    <td>
      <span class="state {row.tone}" role="status"><span class="dot" aria-hidden="true"></span>{row.ended ? row.step : `${row.step}…`}</span>
      <!-- HOST-071: the time counts outside the status, so that a screen reader does not read it each second. -->
      {#if !row.ended}<span class="elapsed">{elapsed(row.queuedAt, now)}</span>{/if}</td>
    <td class="sub">{row.reason}</td>
    <td class="action">
      <FormButton size="sm" tone="ghost" aria-expanded={row.applyId in logs} onclick={() => { onlog(row.applyId); }}>Log</FormButton>
      {#if row.cancellable && oncancel !== undefined}<FormButton size="sm" tone="ghost" onclick={() => { oncancel(row.applyId); }}>Cancel</FormButton>{/if}
      {#if row.ended}<FormButton size="sm" tone="ghost" onclick={() => { ondismiss(row.applyId); }}>Dismiss</FormButton>{/if}
    </td>
  </tr>
  {#if row.applyId in logs}
    <!-- A log is text from a machine: shown as text, never as markup (K10 Section 7). -->
    <tr class="install-log"><td colspan="4"><pre aria-label="Log of the install of {row.name}">{logs[row.applyId] || 'The machine has sent no step yet.'}</pre></td></tr>
  {/if}
{/each}

<style>
  .wash {
    background: var(--status-down-wash);
  }

  .sub {
    display: block;
    color: var(--text-secondary);
  }

  td.sub {
    display: table-cell;
  }

  .state {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    white-space: nowrap;
  }

  /* The dot repeats the word beside it; colour is never the only sign (MAT-005). */
  .dot {
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--status-unknown);
  }

  .down .dot {
    background: var(--status-down);
  }

  .elapsed {
    color: var(--text-secondary);
    font-variant-numeric: tabular-nums;
  }

  .action {
    text-align: end;
    white-space: nowrap;
  }

  pre {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    max-block-size: calc(var(--space-6) * 8);
    overflow: auto;
    background: var(--surface-sunken);
    color: var(--text-secondary);
    font-family: var(--font-mono);
    font-size: var(--text-sm);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
</style>
