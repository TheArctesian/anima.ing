<script lang="ts">
  import { untrack } from 'svelte';
  import type { RecoveryScope } from '../../../mobile/remote/recovery';
  import type { Destination } from '../phone';
  import { preferredModel, rememberModel, validModel } from './model';

  const { scope, target }: { scope: RecoveryScope; target: Destination } = $props();
  let model = $state(untrack(() => preferredModel(scope, target)));
  const runtime = $derived(model.startsWith('@ollama/') ? '@ollama/' : model.startsWith('@lmstudio/') ? '@lmstudio/' : '');

  function change(value: string): void {
    model = value;
    rememberModel(scope, target, model);
  }
</script>

<details>
  <summary>Model{model ? ' · ' + model : ''}</summary>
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
  summary { cursor: pointer; min-block-size: var(--target-min-touch); align-content: center; overflow-wrap: anywhere; }
</style>
