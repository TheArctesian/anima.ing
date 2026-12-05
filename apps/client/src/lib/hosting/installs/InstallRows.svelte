<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { InstallRow } from './installs';

  /** HSE-025: each install that runs on a machine, at the top of its group, in the form of a pull of a model. */
  const { rows, ondismiss }: { rows: readonly InstallRow[]; ondismiss: (applyId: string) => void } = $props();
</script>

{#each rows as row (row.key)}
  <tr class="install" class:wash={row.step === 'Failed'} aria-busy={row.step !== 'Failed'}>
    <th scope="row">{row.name} <span class="sub">Install from Anima</span></th>
    <td><span class="state {row.tone}" role="status"><span class="dot" aria-hidden="true"></span>{row.step === 'Failed' ? 'Failed' : `${row.step}…`}</span></td>
    <td class="sub">{row.reason}</td>
    <td class="action">{#if row.step === 'Failed'}<FormButton size="sm" tone="ghost" onclick={() => { ondismiss(row.applyId); }}>Dismiss</FormButton>{/if}</td>
  </tr>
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

  .action {
    text-align: end;
  }
</style>
