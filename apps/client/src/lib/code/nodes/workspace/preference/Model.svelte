<script lang="ts">
  import { untrack } from 'svelte';
  import type { RecoveryScope } from '../../../mobile/remote/recovery';
  import type { Destination } from '../phone';
  import { preferredModel, rememberModel, validModel } from './model';

  const { scope, target }: { scope: RecoveryScope; target: Destination } = $props();
  let model = $state(untrack(() => preferredModel(scope, target)));
</script>

<details>
  <summary>Model{model ? ' · ' + model : ''}</summary>
  <label>Model for new sessions
    <input aria-label="Model for new sessions" value={model} maxlength="64" autocapitalize="off" spellcheck={false}
      placeholder="Provider default" aria-invalid={!validModel(model)}
      oninput={(event) => { model = event.currentTarget.value.trim(); rememberModel(scope, target, model); }} />
  </label>
  {#if !validModel(model)}
    <small role="alert">This name is invalid. Your last saved model will be used.</small>
  {:else}
    <small>Use a model ID supported by this provider. Leave blank for the default.</small>
  {/if}
</details>

<style>
  details { min-inline-size: 0; max-inline-size: 100%; }
  summary { cursor: pointer; min-block-size: var(--target-min-touch); align-content: center; overflow-wrap: anywhere; }
</style>
