<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { InstallRow } from './installs';

  /** HSE-025: each install that runs on a machine, at the top of its group, in the form of a pull of a model. */
  interface Props {
    fleet: boolean;
    rows: readonly InstallRow[];
    /** The step lines of each install whose log is open, by apply ID. */
    logs: Readonly<Record<string, string>>;
    onlog: (applyId: string) => void;
    ondismiss: (applyId: string) => void;
  }

  const { fleet, rows, logs, onlog, ondismiss }: Props = $props();
</script>

{#each rows as row (row.key)}
  <tr class="install" class:wash={row.step === 'Failed'} aria-busy={row.step !== 'Failed'}>
    <th scope="row">{row.name} <span class="sub">Install from Anima</span></th>
    <td><span class="state {row.tone}" role="status"><span class="dot" aria-hidden="true"></span>{row.step === 'Failed' ? 'Failed' : `${row.step}…`}</span></td>
    <td class="sub" colspan={fleet ? 2 : 1}>{row.reason}</td>
    <td class="action" colspan={fleet ? 2 : 1}>
      <FormButton size="sm" tone="ghost" aria-expanded={row.applyId in logs} onclick={() => { onlog(row.applyId); }}>Log</FormButton>
      {#if row.step === 'Failed'}<FormButton size="sm" tone="ghost" onclick={() => { ondismiss(row.applyId); }}>Dismiss</FormButton>{/if}
    </td>
  </tr>
  {#if row.applyId in logs}
    <!-- A log is text from a machine: shown as text, never as markup (K10 Section 7). -->
    <tr class="install-log"><td colspan={fleet ? 6 : 4}><pre aria-label="Log of the install of {row.name}">{logs[row.applyId] || 'The machine has sent no step yet.'}</pre></td></tr>
  {/if}
{/each}

<style>
  .install > * {
    padding: var(--space-2) var(--space-3);
    overflow-wrap: anywhere;
    text-align: start;
  }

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

  .install > .action {
    text-align: end;
    white-space: normal;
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

  @media (max-width: 767.98px) {
    .install {
      display: grid;
      grid-template-columns: minmax(0, 1fr) auto;
      align-items: center;
      gap: 0 var(--space-2);
      padding-block: var(--space-2);
      border-block-end: var(--border-thin) solid var(--border-subtle);
    }
    .install > * { padding: 0; border: 0; text-align: start; }
    .install > th { font-weight: var(--weight-medium); }
    .install > th .sub { font-weight: var(--weight-regular); }
    .install > .sub { grid-column: 1 / -1; }
    .install > .sub:empty { display: none; }
    .install > .action { grid-area: 1 / 2 / 3 / 3; }
    .action :global(button) {
      min-inline-size: var(--target-min-touch);
      min-block-size: var(--target-min-touch);
    }
    .install-log, .install-log td { display: block; padding: 0; }

    @container (max-width: 21rem) {
      .install { grid-template-columns: minmax(0, 1fr); }
      .install > .action { grid-area: auto; text-align: start; }
    }
  }
</style>
