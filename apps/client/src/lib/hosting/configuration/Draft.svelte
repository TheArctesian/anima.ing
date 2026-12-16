<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import { modes, restart, validPolicy, type Policy, type RecordVersion } from './declaration';

  const { record, comparing, compared, compare, clear, cancel }: {
    record: RecordVersion;
    comparing: boolean;
    compared: boolean;
    compare: (service: string) => void;
    clear: () => void;
    cancel: () => void;
  } = $props();

  let service = $state('');
  let mode = $state<Policy['mode'] | ''>('');
  let limit = $state('');
  const before = $derived(record.services.find((entry) => entry.service === service)?.restartPolicy);
  const after: Policy | null = $derived(mode === '' ? null : { mode, failureLimit: limit === '' ? null : limit });
  const invalid = $derived(after !== null && !validPolicy(after));
</script>

<div class="draft">
  <div class="actions"><strong>Compare a restart policy</strong><span>Local draft</span></div>
  <p>Compare with the latest verified configuration. Closing this view discards the draft.</p>
  <div class="fields">
    <label>Service
      <select bind:value={service} onchange={() => { clear(); mode = ''; limit = ''; }}>
        <option value="">Choose a service</option>
        {#each record.services as entry (entry.service)}
          <option value={entry.service}>{entry.service}</option>
        {/each}
      </select>
    </label>
    <label>Proposed restart
      <select bind:value={mode} disabled={!service} onchange={() => { clear(); limit = ''; }}>
        <option value="">Choose a policy</option>
        {#each Object.entries(modes) as [value, label] (value)}
          <option {value}>{label}</option>
        {/each}
      </select>
    </label>
    {#if mode === 'ON_FAILURE'}
      <label>Retry limit (optional)
        <Input bind:value={limit} inputmode="numeric" autocomplete="off" {invalid} oninput={clear} />
      </label>
    {/if}
  </div>
  {#if invalid}
    <p role="alert">Enter a whole number from 0 to 18446744073709551615 without leading zeros.</p>
  {:else if mode === 'ON_FAILURE'}
    <p>Leave blank to omit the limit. Zero explicitly allows unlimited retries.</p>
  {/if}
  <div class="actions">
    <FormButton busy={comparing} disabled={before === undefined || after === null || invalid} onclick={() => compare(service)}>Compare</FormButton>
    <FormButton tone="ghost" onclick={cancel}>Discard draft</FormButton>
  </div>
  {#if compared && before !== undefined && after !== null}
    <div role="status">
      <strong>{service} · {before?.mode === after.mode && before.failureLimit === after.failureLimit ? 'Identical' : 'Different'}</strong>
      <dl class="fields">
        <div><dt>Recorded</dt><dd>{restart(before)}</dd></div>
        <div><dt>Proposed</dt><dd>{restart(after)}</dd></div>
      </dl>
      <p>Installation unchanged. Restart impact, engine support and rollback are unknown.</p>
    </div>
  {/if}
</div>

<style>
  .draft, [role='status'], label {
    display: grid;
    gap: var(--space-2);
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .draft {
    background: var(--surface-base);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    padding: var(--space-3);
  }

  .fields {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, calc(var(--space-16) * 3)), 1fr));
    gap: var(--space-3);
  }

  select {
    min-inline-size: 0;
    block-size: var(--control-md);
    padding-inline: var(--space-2);
    background: var(--surface-base);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    color: var(--text);
    font: inherit;
  }

  .actions {
    display: flex;
    gap: var(--space-2);
    flex-wrap: wrap;
  }

  [role='status'] {
    border-block-start: var(--border-thin) solid var(--border-subtle);
    padding-block-start: var(--space-3);
  }

  p, dl, dd { margin: 0; }

  dl > div {
    padding: var(--space-3);
    background: var(--surface-sunken);
    border-radius: var(--radius-sm);
  }

  dl > div:last-child {
    border-inline-start: var(--border-focus) solid var(--accent);
  }

  .actions span, dt, p {
    font-size: var(--text-sm);
    color: var(--text-secondary);
  }

  [role='alert'] { color: var(--status-down-text); }
</style>
