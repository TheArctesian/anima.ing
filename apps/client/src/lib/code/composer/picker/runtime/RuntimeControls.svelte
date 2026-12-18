<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { ModelAction, ModelRuntime } from '$lib/desktop/model-chat';
  import type { RuntimeChanges } from '../../../mode/runtime.svelte';

  const { changes, model, loaded }: { loaded: boolean | undefined; changes: RuntimeChanges; model: string | undefined } = $props();
  const studio = $derived(model?.startsWith('@lmstudio/') === true);
  const installed = $derived(studio || model?.startsWith('@ollama/') ? model?.slice(model.indexOf('/') + 1) : '');
  let runtime = $state<ModelRuntime>('ollama');
  let name = $state('');
  let review = $state<{ runtime: ModelRuntime; action: ModelAction; name: string }>();

  function download(): void {
    if (name.trim()) review = { runtime, action: 'download', name: name.trim() };
  }

  function confirm(): void {
    if (!review) return;
    void changes.run(review.runtime, review.action, review.name, true);
    review = undefined;
  }
</script>

<section aria-label="Models on this computer">
  {#if changes.busy}
    <FormButton size="sm" onclick={() => void changes.cancel()}>{changes.tracking ? 'Stop tracking' : 'Cancel'}</FormButton>
  {:else if review}
    {#if review.action === 'download'}
      <span>Download {review.name} from the {review.runtime === 'ollama' ? 'Ollama registry' : 'LM Studio catalog'} to this computer? This may use several GB of disk space.</span>
      {#if review.runtime === 'lmstudio'}
        <span>Stopping tracking leaves the download running in LM Studio.</span>
      {:else}
        <span>This may update an existing tag.</span>
      {/if}
    {:else}
      <span>{review.action === 'load' ? 'Load' : 'Unload'} {review.name} in LM Studio on this computer?</span>
    {/if}
    <FormButton size="sm" tone="primary" onclick={confirm}>Confirm {review.action}</FormButton>
    <FormButton size="sm" onclick={() => { review = undefined; }}>Back</FormButton>
  {:else}
    {#if installed}
      {@const selected = installed}
      <span>{selected}</span>
      {#if studio}
        {#if loaded === false}
          <FormButton size="sm" onclick={() => { review = { runtime: 'lmstudio', action: 'load', name: selected }; }}>Load</FormButton>
        {:else if loaded}
          <FormButton size="sm" onclick={() => { review = { runtime: 'lmstudio', action: 'unload', name: selected }; }}>Unload</FormButton>
        {/if}
      {:else}
        <FormButton size="sm" onclick={() => void changes.run('ollama', 'load', selected)}>Load for 5 min</FormButton>
        <FormButton size="sm" onclick={() => void changes.run('ollama', 'unload', selected)}>Unload</FormButton>
      {/if}
    {/if}
    <select aria-label="Download with" bind:value={runtime}>
      <option value="ollama">Ollama</option>
      <option value="lmstudio">LM Studio</option>
    </select>
    <label>{runtime === 'ollama' ? 'Ollama model' : 'LM Studio catalog ID'}
      <input maxlength="128" placeholder={runtime === 'ollama' ? 'llama3.2:3b' : 'ibm/granite-4-micro'} bind:value={name} onkeydown={(event) => {
        if (event.key !== 'Enter' || event.isComposing) return;
        event.preventDefault();
        download();
      }} />
    </label>
    <FormButton size="sm" disabled={!name.trim()} onclick={download}>Download…</FormButton>
  {/if}
  {#if !review && changes.status}
    <span role={changes.failed ? 'alert' : 'status'}>{changes.status}</span>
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

  input, select {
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
