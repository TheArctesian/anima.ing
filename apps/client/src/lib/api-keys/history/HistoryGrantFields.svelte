<script lang="ts">
  import { tick } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { emptyHistoryGrant, MAX_HISTORY_GRANTS, type ApplicationHistoryGrantDraft } from './grants';

  interface Props {
    id: string;
    enabled: boolean;
    rows: readonly ApplicationHistoryGrantDraft[];
    problem: string;
    title?: string;
    choice?: string;
    help?: string;
    onToggle: (enabled: boolean) => void;
    onRows: (rows: ApplicationHistoryGrantDraft[]) => void;
  }

  const { id, enabled, rows, problem, onToggle, onRows,
    title = 'Application history', choice = 'Grant scoped history',
    help = 'Read job state and timestamps for selected installations. Each grant expires separately and ends if the app is reinstalled.',
  }: Props = $props();

  async function focusPair(rowId: number): Promise<void> {
    await tick();
    const field = document.getElementById(`${id}-application-${String(rowId)}`);
    field?.focus({ preventScroll: true });
    field?.scrollIntoView?.({ block: 'center', behavior: 'instant' });
  }

  function remove(index: number): void {
    const remaining = rows.filter((_, position) => position !== index);
    const nearest = remaining[index] ?? remaining.at(-1);
    if (!nearest) return;
    onRows(remaining);
    void focusPair(nearest.rowId);
  }

  function add(): void {
    const next = Math.max(0, ...rows.map((row) => row.rowId)) + 1;
    onRows([...rows, emptyHistoryGrant(next)]);
    void focusPair(next);
  }

  function change(index: number, field: Exclude<keyof ApplicationHistoryGrantDraft, 'rowId'>, value: string): void {
    onRows(rows.map((row, position) => position === index ? { ...row, [field]: value } : row));
  }
</script>

<fieldset aria-describedby="{id}-about {id}-problem">
  <legend>{title}</legend>
  <label class="choice">
    <input {id} type="checkbox" checked={enabled} onchange={(event) => onToggle(event.currentTarget.checked)} />
    {choice}
  </label>
  <small id="{id}-about">{help}</small>
  {#if enabled}
    {#each rows as row, index (row.rowId)}
      <fieldset class="pair">
        <legend>Application and machine {index + 1}</legend>
        <label><span>Application UUID</span>
          <input id="{id}-application-{row.rowId}" value={row.applicationId} autocomplete="off" spellcheck="false" autocapitalize="none" oninput={(event) => change(index, 'applicationId', event.currentTarget.value)} />
        </label>
        <label><span>Machine UUID</span>
          <input value={row.deviceId} autocomplete="off" spellcheck="false" autocapitalize="none" oninput={(event) => change(index, 'deviceId', event.currentTarget.value)} />
        </label>
        <label><span>Grant expiry in local time</span>
          <input type="datetime-local" value={row.expiry} oninput={(event) => change(index, 'expiry', event.currentTarget.value)} />
        </label>
        {#if rows.length > 1}
          <FormButton type="button" onclick={() => remove(index)}>Remove pair {index + 1}</FormButton>
        {/if}
      </fieldset>
    {/each}
    {#if rows.length < MAX_HISTORY_GRANTS}
      <FormButton type="button" onclick={add}>Add a pair</FormButton>
    {/if}
  {/if}
  <small id="{id}-problem" class="problem" aria-live="polite">{problem}</small>
</fieldset>

<style>
  fieldset {
    display: grid;
    justify-items: start;
    gap: var(--space-2);
    border: 0;
    margin: 0;
    min-inline-size: 0;
    padding: 0;
  }

  legend, small, span {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  legend { padding: 0; }
  .choice { display: inline-flex; align-items: center; gap: var(--space-2); }

  @media (pointer: coarse), (max-width: 767.98px) {
    .choice, fieldset > :global(button) {
      min-block-size: var(--target-min-touch);
      min-inline-size: var(--target-min-touch);
    }
  }

  .pair {
    box-sizing: border-box;
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    padding: var(--space-3);
    inline-size: 100%;
  }

  .pair > label { display: grid; gap: var(--space-1); inline-size: 100%; }
  .pair input {
    box-sizing: border-box;
    min-inline-size: 0;
    inline-size: 100%;
    min-block-size: var(--target-min-touch);
    padding: var(--space-2) var(--space-3);
    background: var(--surface-raised);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    color: var(--text);
    font: inherit;
  }
  .problem:empty { display: none; }
  .problem:not(:empty) {
    padding-inline-start: var(--space-2);
    border-inline-start: var(--border-focus) solid var(--status-down);
    color: var(--text);
  }
</style>
