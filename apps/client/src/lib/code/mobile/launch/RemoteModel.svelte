<script lang="ts">
  import { validModel } from '../../nodes/workspace/preference/model';
  const { model, choose, disabled, supervised }: {
    model: string; choose: (model: string) => void; disabled: boolean; supervised: boolean;
  } = $props();
  const runtime = $derived(model.startsWith('@ollama/') ? '@ollama/' : model.startsWith('@lmstudio/') ? '@lmstudio/' : '');
</script>

<details>
  <summary>Model · {model || 'Provider default'}</summary>
  <div role="group" aria-label="Runtime on selected computer">
    {#each [['Provider', ''], ['Ollama', '@ollama/'], ['LM Studio', '@lmstudio/']] as [label, prefix] (label)}
      <button type="button" {disabled} aria-pressed={runtime === prefix}
        onclick={() => { if (prefix !== undefined && prefix !== runtime) choose(prefix); }}>{label}</button>
    {/each}
  </div>
  {#if runtime}
    <label>Installed model ID
      <input {disabled} autocapitalize="off" spellcheck={false} maxlength={255 - runtime.length}
        value={model.slice(runtime.length)} aria-invalid={!validModel(model)}
        oninput={(event) => choose(runtime + event.currentTarget.value.trim())} />
    </label>
    <small>Runs on the selected computer with supervised tools. The hub receives the model ID.</small>
  {/if}
</details>
{#if runtime && (!validModel(model) || !supervised)}
  <small role="alert">{!supervised ? 'Select Supervised access to use a local model.' : 'Enter an installed model ID to continue.'}</small>
{/if}

<style>
  details { min-inline-size: 0; overflow-wrap: anywhere; }
  summary { cursor: pointer; align-content: center; }
  div { display: flex; gap: var(--space-2); flex-wrap: wrap; }
  label { display: grid; gap: var(--space-1); }
  button, input, summary { min-block-size: var(--target-min-touch); }
  button, input { min-inline-size: 0; background: var(--surface-raised); color: var(--text); padding-inline: var(--space-3); border: var(--border-thin) solid var(--border-subtle); border-radius: var(--radius-md); font: inherit; }
  button[aria-pressed='true'] { border-color: currentColor; }
  small { color: var(--text-secondary); }
</style>
