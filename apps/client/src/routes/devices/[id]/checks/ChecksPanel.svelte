<script lang="ts">
  import type { DeviceCheck } from '$lib/checks/api';
  import type { CheckFormValues } from '$lib/checks/form/model/values';
  import ConfirmModal from '$lib/forms/modal/ConfirmModal.svelte';
  import type { HubResult } from '$lib/hub/hub';
  import Icon from '$lib/icons/Icon.svelte';
  import { press } from '$lib/motion/roles/press';
  import { reorderMotion } from '$lib/motion/roles/reorder.svelte';
  import { listRow } from '$lib/motion/roles/transitions';
  import type { OpenHistory } from '../detail.svelte';
  import CheckEditor from './CheckEditor.svelte';
  import CheckHistory from './CheckHistory.svelte';
  import CheckRow from './CheckRow.svelte';
  import { checkRowText } from './rows';

  interface Props {
    checks: readonly DeviceCheck[];
    history: OpenHistory | null;
    now: () => Date;
    onHistory: (checkId: string) => void;
    onCloseHistory: () => void;
    onPause: (check: DeviceCheck, paused: boolean) => Promise<HubResult<unknown>>;
    /** `check` is null for a new one (Section 6.4). */
    onSave: (check: DeviceCheck | null, values: CheckFormValues) => Promise<HubResult<unknown>>;
    onDelete: (check: DeviceCheck) => Promise<HubResult<unknown>>;
  }

  const { checks, history, now, onHistory, onCloseHistory, onPause, onSave, onDelete }: Props = $props();

  /** The check the editor shows; kept after close so the modal's exit keeps its title. */
  let edited = $state<DeviceCheck | null>(null);
  let editing = $state(false);
  let deleting = $state<DeviceCheck | null>(null);
  const opened = $derived(checks.find((check) => check.id === history?.checkId));
  /** The Expires column shows only when a check of the list has an expiry to show. */
  const expiries = $derived(checks.some((check) => checkRowText(check).expiry !== null));
  /** A check that is added or deleted fades where it stands; the rows after it slide to their places (5.7.3, Reorder). */
  const track = reorderMotion(() => checks.map((check) => check.id).join('\n'));

  function edit(check: DeviceCheck | null): void {
    edited = check;
    editing = true;
  }

  function save(values: CheckFormValues): Promise<HubResult<unknown>> {
    return onSave(edited, values);
  }
</script>

<div class="checks" class:expiries>
  <button type="button" class="add" onclick={() => { edit(null); }} {@attach press()}>
    <Icon name="carbon:add" size="sm" />Add check
  </button>
  {#if checks.length > 0}
    <!-- The heads of the columns, for the eye: each row already names its own values. Hidden where a row has three lines. -->
    <div class="heads" aria-hidden="true"><span>Name</span><span>Type</span><span>Status</span><span>Response</span>{#if expiries}<span>Expires</span>{/if}<span></span></div>
  {/if}
  <ul class="rows" aria-label="Checks">
    {#each checks as check, index (check.id)}
      <li transition:listRow={{ index }} {@attach track(check.id)}>
      <CheckRow
        {check}
        open={history?.checkId === check.id}
        onHistory={() => {
          if (history?.checkId === check.id) onCloseHistory();
          else onHistory(check.id);
        }}
        onPause={(paused) => onPause(check, paused)}
        onEdit={() => { edit(check); }}
        onDelete={() => { deleting = check; }}
      />
      </li>
    {:else}
      <li class="none">No checks yet</li>
    {/each}
  </ul>
  {#if history !== null && opened !== undefined}
    <CheckHistory checkId={opened.id} name={opened.name} pages={history.pages} {now} onClose={onCloseHistory} />
  {/if}
</div>

<CheckEditor
  open={editing}
  check={edited}
  {checks}
  onSave={save}
  onClose={() => {
    editing = false;
  }}
/>

{#if deleting !== null}
  {@const target = deleting}
  <ConfirmModal
    open
    title="Delete check"
    body="Delete {target.name}? Its heartbeat history goes too."
    confirmLabel="Delete {target.name}"
    onConfirm={async () => {
      const result = await onDelete(target);
      if (result.ok) deleting = null;
      return result;
    }}
    onCancel={() => {
      deleting = null;
    }}
  />
{/if}

<style>
  .checks {
    /* The actions have a width of their own (Pause or Resume, Edit, Delete), so the heads stand over the values. */
    --check-columns: minmax(0, 2fr) minmax(0, 1fr) minmax(0, 1fr) minmax(0, 1fr) var(--check-actions);
    --check-actions: calc(var(--target-min-desktop) * 3 + var(--space-1) * 4 + var(--space-2) * 3);
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  /* The column heads of the Devices list: small, medium weight, secondary, sentence case (row G of the site language plan). */
  .heads {
    display: grid;
    grid-template-columns: var(--check-columns);
    gap: var(--space-2);
    margin-block-end: calc(var(--space-4) * -1);
    padding-block-end: var(--space-1);
    border-block-end: var(--border-thin) solid var(--border-subtle);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  /* The name of a row is a button with its own inner space: the head starts where its text starts. */
  .heads span:first-child {
    padding-inline-start: var(--space-2);
  }

  /* Same edge as `CheckRow`'s narrow layout: the medium edge of `$lib/motion/tokens`, less 0.02px. */
  @media (max-width: 1100.98px) {
    .heads {
      display: none;
    }
  }

  .expiries {
    --check-columns: minmax(0, 2fr) minmax(0, 1fr) minmax(0, 1fr) minmax(0, 1fr) minmax(0, 2fr) var(--check-actions);
  }

  /* No check has an expiry: the column and its line in a narrow row go. */
  .checks:not(.expiries) :global(.expiry) {
    display: none;
  }

  .rows {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .none {
    color: var(--text-secondary);
  }

  .add {
    align-self: flex-start;
    box-sizing: border-box;
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    min-block-size: var(--control-md);
    margin-inline-start: calc(var(--space-2) * -1);
    padding: 0 var(--space-2);
    border: 0;
    border-radius: var(--radius-md);
    background: none;
    color: var(--text-secondary);
    font: inherit;
    transition: background-color var(--duration-fast) var(--ease-enter);
  }

  /* A quiet action, as the actions of the rows: no edge and no fill until the pointer is on it. */
  .add:hover {
    background: var(--surface-hover);
    color: var(--text);
  }

  @media (pointer: coarse), (max-width: 767.98px) {
    .add { min-block-size: var(--target-min-touch); }
  }

  .add:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: var(--border-focus);
  }
</style>
