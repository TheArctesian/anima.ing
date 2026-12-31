<script lang="ts">
  import CodeIcon from '../../../icons/CodeIcon.svelte';
  import '../../../mobile/disclosure/summary.css';
  import { useHub } from '$lib/hub/context';
  import { nodeCodeApi } from '../../api';
  import { discoverModels } from './discovery';
  import { untrack } from 'svelte';
  import type { RecoveryScope } from '../../../mobile/remote/recovery';
  import type { Destination } from '../phone';
  import { preferredModel, rememberModel, validModel } from './model';

  const { scope, target }: { scope: RecoveryScope; target: Destination } = $props();
  const api = nodeCodeApi(useHub());
  let ids = $state<string[]>([]);
  let busy = $state(false);
  let note = $state('');
  let controller: AbortController | undefined;
  $effect(() => {
    const current = target;
    if (current) { ids = []; note = ''; busy = false; }
    return () => controller?.abort();
  });

  async function discover() {
    if (busy) return;
    const attempt = new AbortController();
    controller = attempt;
    busy = true;
    note = '';
    try {
      const found = await discoverModels(api, target, attempt.signal);
      if (attempt.signal.aborted) return;
      ids = found;
      if (!ids.length) note = 'No models reported. You can enter a model ID.';
    } catch (error) {
      if (!attempt.signal.aborted) note = error instanceof Error ? error.message : 'Model list unavailable.';
    } finally {
      if (!attempt.signal.aborted) busy = false;
    }
  }
  let model = $state(untrack(() => preferredModel(scope, target)));
  const runtime = $derived(model.startsWith('@ollama/') ? '@ollama/' : model.startsWith('@lmstudio/') ? '@lmstudio/' : '');

  function change(value: string): void {
    model = value;
    rememberModel(scope, target, model);
  }
</script>

<details ontoggle={(event) => { if (event.currentTarget.open && target.project && !ids.length) void discover(); }}>
  <summary class="code-phone-disclosure"><span>Model{model ? ' · ' + model : ''}</span><CodeIcon name="chevron-down" /></summary>
  {#if target.project}
    <button type="button" disabled={busy} onclick={discover}>{busy ? 'Checking…' : 'Check installed models'}</button>
    {#if note}<small role="status">{note}</small>{/if}
    {#if ids.length}
      <label>Installed models
        <select value={ids.includes(model) ? model : ''} onchange={(event) => change(event.currentTarget.value)}>
          <option value="">Provider default</option>
          {#each ids as id (id)}<option value={id}>{id}</option>{/each}
        </select>
      </label>
    {/if}
  {/if}
  <label>Runtime
    <select value={runtime} onchange={(event) => change(event.currentTarget.value)}>
      <option value="">Provider</option>
      <option value="@ollama/">Workspace Ollama</option>
      <option value="@lmstudio/">Workspace LM Studio</option>
    </select>
  </label>
  <label>Model for new sessions
    <input aria-label="Model for new sessions" value={model.slice(runtime.length)} maxlength={runtime ? 255 - runtime.length : 64} autocapitalize="off" spellcheck={false}
      placeholder={runtime ? 'Installed model ID' : 'Provider default'} aria-invalid={!validModel(model)}
      oninput={(event) => change(runtime + event.currentTarget.value.trim())} />
  </label>
  {#if !validModel(model)}
    <small role="alert">Enter a valid model ID before starting a session.</small>
  {:else}
    <small>{runtime ? 'Use a model installed inside this workspace. It must pass a tool check.' : 'Leave blank for the provider default.'}</small>
  {/if}
</details>

<style>
  details { min-inline-size: 0; max-inline-size: 100%; }
</style>
