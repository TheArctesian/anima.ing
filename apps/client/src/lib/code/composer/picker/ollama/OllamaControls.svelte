<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { Ollama } from '../../../mode/ollama.svelte';

  const { ollama, model }: { ollama: Ollama; model: string | undefined } = $props();
  const installed = $derived(model?.startsWith('@ollama/') ? model.slice('@ollama/'.length) : '');
  let name = $state('');
  let review = $state('');

  function confirm(): void {
    if (!review) return;
    void ollama.run('download', review, true);
    review = '';
  }
</script>

<section aria-label="Ollama on this computer">
  {#if ollama.busy}
    <FormButton size="sm" onclick={() => void ollama.cancel()}>Cancel</FormButton>
  {:else if review}
    <span>Download {review} from the Ollama registry to this computer? This may use several GB of disk space and update an existing tag.</span>
    <FormButton size="sm" tone="primary" onclick={confirm}>Confirm download</FormButton>
    <FormButton size="sm" onclick={() => { review = ''; }}>Back</FormButton>
  {:else}
    {#if installed}
      <span>{installed}</span>
      <FormButton size="sm" onclick={() => void ollama.run('load', installed)}>Load for 5 min</FormButton>
      <FormButton size="sm" onclick={() => void ollama.run('unload', installed)}>Unload</FormButton>
    {/if}
    <label>Ollama model
      <input maxlength="128" placeholder="llama3.2:3b" bind:value={name} onkeydown={(event) => {
        if (event.key !== 'Enter' || event.isComposing) return;
        event.preventDefault();
        review = name.trim();
      }} />
    </label>
    <FormButton size="sm" disabled={!name.trim()} onclick={() => { review = name.trim(); }}>Download…</FormButton>
  {/if}
  {#if !review && ollama.status}
    <span role={ollama.failed ? 'alert' : 'status'}>{ollama.status}</span>
  {/if}
</section>

<style>
  section, label {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  section {
    border-block-start: var(--border-thin) solid var(--code-composer-picker-line);
    padding: var(--space-2) var(--space-3);
    font-size: var(--code-text-meta);
    color: var(--text-secondary);
    max-block-size: 70%;
    overflow: auto;
    overflow-wrap: anywhere;
  }

  span { flex-basis: 100%; }

  label { flex: 1 1 55%; min-inline-size: 0; }

  input {
    min-inline-size: 0;
    flex: 1;
    font: inherit;
    color: var(--text);
    background: transparent;
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-sm);
    padding: var(--space-1);
  }

  [role='alert'] { color: var(--status-down-text); }
</style>
