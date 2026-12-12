<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { ModelCopy } from './api';
  import { canKeep, loadStateWord } from './rows';
  import type { CopiesStore } from './store.svelte';

  const { copy, store }: { copy: ModelCopy; store: CopiesStore } = $props();
  const instance = $props.id();
  const request = $derived(store.keepRequests.get(copy.id));
  const busy = $derived(store.keepBusy.has(copy.id));
  let editedIdle = $state<number | undefined>();
  const idle = $derived(editedIdle ?? request?.idleSeconds ?? copy.load?.idleSeconds ?? 900);
  const validIdle = $derived(Number.isInteger(idle) && idle >= 60 && idle <= 86400);
  const loadReadAt = $derived(copy.load === null ? null : new Date(copy.load.readAt));
  const acceptedAfterJob = $derived(request?.status?.endedAt !== null && request?.status?.endedAt !== undefined
    && copy.load !== null && Date.parse(copy.load.readAt) >= Date.parse(request.status.endedAt));

  function changeIdle(event: Event): void {
    if (event.currentTarget instanceof HTMLInputElement) editedIdle = event.currentTarget.valueAsNumber;
  }
</script>

<section aria-labelledby={instance}>
  <h4 id={instance}>Memory policy</h4>
  <dl>
    <div><dt>Persisted policy</dt><dd>Unknown</dd></div>
    <div>
      <dt>Last observed load</dt>
      <dd>{copy.load === null ? 'Unknown' : loadStateWord(copy.load)}</dd>
      {#if copy.load !== null && loadReadAt !== null}
        <dd>{copy.load.pinned ? 'Pinned' : 'Unpinned'} · {copy.load.idleSeconds} s idle</dd>
        <dd><time datetime={copy.load.readAt}>{loadReadAt.toLocaleString()}</time></dd>
        {#if request?.status?.endedAt && !acceptedAfterJob}<dd>The Hub accepted this report before the job ended.</dd>{/if}
      {/if}
    </div>
    {#if request}
      <div><dt>Requested policy</dt><dd>{request.pinned ? 'Pin' : 'Unpin'} · {request.idleSeconds} s idle</dd></div>
      <div>
        <dt>Keep job</dt>
        <dd role="status">{request.status?.state.toLowerCase() ?? 'Status unknown'}{request.status?.reason ? ` · ${request.status.reason}` : ''}</dd>
        <dd><code>{request.job}</code></dd>
        {#if request.error !== ''}<dd role="alert">{request.error}</dd>{/if}
        <dd><FormButton size="sm" tone="ghost" busy={busy} pendingLabel="Reading" onclick={() => void store.readKeepJob(copy.id)}>Read job status</FormButton></dd>
      </div>
    {/if}
  </dl>
  {#if canKeep(copy)}
    <div class="actions">
      <label>
        Idle timeout (seconds)
        <input type="number" min="60" max="86400" step="1" value={idle} oninput={changeIdle}>
      </label>
      <FormButton size="sm" tone="ghost" aria-disabled={busy || !validIdle} onclick={() => void store.keep(copy.id, true, idle)}>Request pin</FormButton>
      <FormButton size="sm" tone="ghost" aria-disabled={busy || !validIdle} onclick={() => void store.keep(copy.id, false, idle)}>Request unpin</FormButton>
    </div>
  {/if}
</section>

<style>
  section {
    display: grid;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-1);
    border-block-start: 1px solid var(--border-subtle);
    font-size: var(--text-sm);
  }

  h4, dl, dd { margin: 0; }
  h4 { font-size: var(--text-sm); }
  dt { color: var(--text-secondary); }
  dd { overflow-wrap: anywhere; }
  dl {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, max(10rem, 45%)), 1fr));
    gap: var(--space-3);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--space-2);
  }

  label {
    display: grid;
    gap: var(--space-1);
    color: var(--text-secondary);
  }

  input {
    box-sizing: border-box;
    inline-size: 100%;
    min-inline-size: 0;
    padding: var(--space-1) var(--space-2);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-sm);
    background: var(--surface-base);
    color: var(--text-primary);
  }
</style>
