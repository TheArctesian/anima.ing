<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { OsUpdate } from './update.svelte';

  const { update }: { update: OsUpdate } = $props();
  const status = $derived(update.status);
  const slot = $derived(status?.window);
  let local = $state('');
  let minutes = $state(60);
  let review = $state<{ revision: string; version: string; start: number; end: number } | null>(null);
  let cancelId = $state<string | null>(null);
  let error = $state('');
  const format = (seconds: number) => new Date(seconds * 1000).toLocaleString(undefined, {
    dateStyle: 'medium', timeStyle: 'short',
  });
  const zone = Intl.DateTimeFormat().resolvedOptions().timeZone;

  function preview() {
    const start = new Date(local).getTime() / 1000;
    const now = Date.now() / 1000;
    if (!Number.isFinite(start) || start <= now || start > now + 30 * 86400) {
      error = 'Choose a future time within 30 days.';
      return;
    }
    if (!status?.review.activate || !status.version) return;
    error = '';
    review = { revision: status.review.activate, version: status.version, start, end: start + minutes * 60 };
  }

  function schedule() {
    if (!review) return;
    void update.changeWindow({ action: 'SCHEDULE', reviewRevision: review.revision, startsAt: String(review.start), endsAt: String(review.end) });
    review = null;
  }
</script>

{#if slot?.phase && slot.phase !== 'none'}
  <p>Restart window {slot.phase}{slot.version ? ' for ' + slot.version : ''}</p>
  {#if slot.start && slot.end}<p>{format(slot.start)} – {format(slot.end)} ({zone})</p>{/if}
  {#if slot.reason}<p>{slot.reason}</p>{/if}
{/if}
{#if status?.windowControl && slot}
  {#if slot.pending && slot.id}
    {#if cancelId === slot.id}
      <FormButton busy={update.busy || status.running} onclick={() => {
        if (cancelId) void update.changeWindow({ action: 'CANCEL_WINDOW', windowId: cancelId });
        cancelId = null;
      }}>Confirm cancellation</FormButton>
      <FormButton tone="ghost" onclick={() => { cancelId = null; }}>Keep window</FormButton>
    {:else}
      <FormButton onclick={() => { cancelId = slot.id; }}>Cancel window</FormButton>
    {/if}
  {:else if !slot.blocked && status.phase === 'staged' && status.review.activate && status.version}
    <details>
      <summary>Schedule a restart</summary>
      {#if review}
        <p>Restart to install {review.version} between {format(review.start)} and {format(review.end)} ({zone})? Open sessions will disconnect.</p>
        <FormButton busy={update.busy || status.running} onclick={schedule}>Confirm schedule</FormButton>
        <FormButton tone="ghost" onclick={() => { review = null; }}>Edit</FormButton>
      {:else}
        <label>Start ({zone})<input type="datetime-local" bind:value={local} /></label>
        <label>Allow up to<select bind:value={minutes}>
          <option value={30}>30 minutes</option>
          <option value={60}>1 hour</option>
          <option value={120}>2 hours</option>
        </select></label>
        {#if error}<p role="alert">{error}</p>{/if}
        <FormButton busy={update.busy || status.running} onclick={preview}>Review schedule</FormButton>
      {/if}
    </details>
  {/if}
{/if}

<style>
  details, label { min-inline-size: 0; overflow-wrap: anywhere; }
  summary { cursor: pointer; padding-block: 0.75rem; min-block-size: 44px; }
  label { display: grid; grid-template-columns: minmax(0, 1fr); gap: var(--space-2); margin-block: var(--space-2); }
  input, select { font: inherit; min-inline-size: 0; max-inline-size: 100%; min-block-size: 44px; color-scheme: inherit; }
</style>
