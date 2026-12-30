<script lang="ts">
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import '../disclosure/summary.css';
  import { validRemoteModel } from '../../nodes/workspace/preference/model';
  import { useHub } from '$lib/hub/context';
  import { remoteModels } from '../api';
  const hub = useHub();
  const { device, model, choose, disabled, supervised }: {
    device: string; model: string; choose: (model: string) => void; disabled: boolean; supervised: boolean;
  } = $props();
  const runtimes = [['Provider', ''], ['Ollama', '@ollama/'], ['LM Studio', '@lmstudio/'], ['Custom', '@local/']] as const;
  const runtime = $derived(runtimes.find(([, prefix]) => prefix && model.startsWith(prefix))?.[1] ?? '');
  let open = $state(false);
  let revision = $state(0);
  let result = $state.raw<Awaited<ReturnType<typeof remoteModels>> | null>(null);
  const choices = $derived(result?.ok ? [...new Set(result.value.filter((id) => id.startsWith(runtime) && validRemoteModel(id)))] : []);

  $effect(() => {
    result = null;
    if (!open) return;
    const request = revision;
    let active = true;
    void remoteModels(hub, device).then((reply) => {
      if (active && request === revision) result = reply;
    });
    const timer = setTimeout(() => { revision++; }, 30_000);
    return () => { active = false; clearTimeout(timer); };
  });
</script>

<details bind:open>
  <summary class="code-phone-disclosure"><span>Model · {model || 'Provider default'}</span><CodeIcon name="chevron-down" /></summary>
  <div role="group" aria-label="Runtime on selected computer">
    {#each runtimes as [label, prefix] (label)}
      <button type="button" {disabled} aria-pressed={runtime === prefix}
        onclick={() => { if (prefix !== runtime) choose(prefix); }}>{label}</button>
    {/each}
  </div>
  {#if open}
    {#if !result}
      <small role="status">Checking shared models…</small>
    {:else if choices.length}
      <div role="group" aria-label="Installed models">
        {#each choices as id (id)}
          <button type="button" {disabled} aria-pressed={model === id} onclick={() => { choose(id); }}>
            {runtime ? id.slice(runtime.length) : id}
          </button>
        {/each}
      </div>
    {:else}
      <small>{result.ok ? 'No models shared for this selection.' : 'Shared list unavailable.'}
        To share installed IDs, run <code>anima-daemon threads share-models on</code> on the selected computer.</small>
    {/if}
    <button type="button" {disabled} aria-disabled={!result || disabled} onclick={() => { if (result && !disabled) revision++; }}>Refresh models</button>
  {/if}
  {#if runtime}
    <label>{runtime === '@local/' ? 'Trusted port and model ID (e.g. 8080/org/model)' : 'Installed model ID'}
      <input {disabled} autocapitalize="off" spellcheck={false} maxlength={255 - runtime.length}
        value={model.slice(runtime.length)} aria-invalid={!validRemoteModel(model)}
        oninput={(event) => choose(runtime + event.currentTarget.value.trim())} />
    </label>
    <small>Runs on the selected computer with supervised tools. The hub receives the model ID.</small>
  {/if}
</details>
{#if runtime && (!validRemoteModel(model) || !supervised)}
  <small role="alert">{!supervised ? 'Select Supervised access to use a local model.' : 'Choose an installed model or enter its ID.'}</small>
{/if}

<style>
  details { min-inline-size: 0; overflow-wrap: anywhere; }
  details[open] > :not(summary) { margin-block-start: var(--space-2); }
  details > small { display: block; }
  div { display: flex; gap: var(--space-2); flex-wrap: wrap; }
  label { display: grid; gap: var(--space-1); }
  button, input { min-block-size: var(--target-min-touch); }
  button, input { min-inline-size: 0; background: var(--surface-raised); color: var(--text); padding-inline: var(--space-3); border: var(--border-thin) solid var(--border-subtle); border-radius: var(--radius-md); font: inherit; }
  button[aria-disabled='true'] { cursor: wait; color: var(--text-tertiary); }
  button[aria-pressed='true'] { border-color: currentColor; }
  small { color: var(--text-secondary); }
</style>
