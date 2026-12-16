<script lang="ts">
  import { untrack } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { ComputePolicy, ComputePolicyInput } from './api';

  const { policy, busy, problem, oncancel, onsave }: {
    policy: ComputePolicy;
    busy: boolean;
    problem: string;
    oncancel: () => void;
    onsave: (input: ComputePolicyInput) => void;
  } = $props();

  const initial = untrack(() => policy);
  let memory = $state<number | undefined>(initial.memorySharePercent);
  let disk = $state<number | undefined>(initial.diskSharePercent);
  let quiet = $state(initial.quietHours !== null);
  let start = $state(initial.quietHours?.start ?? '22:00');
  let end = $state(initial.quietHours?.end ?? '07:00');
  let zone = $state(initial.quietHours?.timeZone ?? Intl.DateTimeFormat().resolvedOptions().timeZone);
  let mains = $state(initial.mainsOnly);
  let idle = $state(initial.idleOnly);
  let local = $state(initial.localOnly);

  function save(event: SubmitEvent): void {
    event.preventDefault();
    if (busy || memory === undefined || disk === undefined) return;
    onsave({
      memorySharePercent: memory,
      diskSharePercent: disk,
      quietHours: quiet ? { start, end, timeZone: zone.trim() } : null,
      mainsOnly: mains,
      idleOnly: idle,
      ...(local === initial.localOnly ? {} : { localOnly: local }),
    });
  }
</script>

<form aria-label="Edit compute policy" onsubmit={save}>
  <fieldset disabled={busy}>
    <div class="shares">
      <label>Memory share (%) <input type="number" min="1" max="100" step="1" required bind:value={memory} /></label>
      <label>Disk share (%) <input type="number" min="1" max="100" step="1" required bind:value={disk} /></label>
    </div>
    <label class="choice"><input type="checkbox" bind:checked={quiet} /> Set quiet hours</label>
    {#if quiet}
      <div class="hours">
        <label>Start <input type="time" required bind:value={start} /></label>
        <label>End <input type="time" required bind:value={end} /></label>
        <label>Time zone <input type="text" placeholder="Europe/London" required bind:value={zone} /></label>
      </div>
    {/if}
    <label class="choice"><input type="checkbox" bind:checked={mains} /> Use mains power only</label>
    <label class="choice"><input type="checkbox" bind:checked={idle} /> Wait while the operator is active</label>
    <label class="choice"><input type="checkbox" bind:checked={local} /> Keep model inference local to this machine</label>
    <p>Local models can still run. This machine will neither use nor provide memory for a shared model.</p>
  </fieldset>
  {#if problem !== ''}<p role="alert">{problem}</p>{/if}
  <div class="actions">
    <FormButton size="sm" tone="primary" type="submit" {busy}>Save policy</FormButton>
    <FormButton size="sm" disabled={busy} onclick={oncancel}>Cancel</FormButton>
  </div>
</form>

<style>
  form,
  fieldset {
    display: grid;
    gap: var(--space-3);
    min-inline-size: 0;
  }

  fieldset {
    margin: 0;
    padding: 0;
    border: 0;
  }

  .shares,
  .hours {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 9rem), 1fr));
    gap: var(--space-3);
  }

  label {
    display: grid;
    gap: var(--space-1);
  }

  label.choice {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  input:not([type='checkbox']) {
    box-sizing: border-box;
    inline-size: 100%;
    min-block-size: var(--control-sm);
    padding-inline: var(--space-2);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-base);
    color: var(--text);
    font: inherit;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  p {
    margin: 0;
    color: var(--status-down-text);
  }
</style>
