<script lang="ts">
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import ComposeEditor from '../ComposeEditor.svelte';
  import RepositorySource, { type Source } from '../RepositorySource.svelte';
  import type { ApplyCalls, ApplyTarget, ComposeCheck } from '../api';

  interface Props {
    calls: ApplyCalls;
    targets: readonly ApplyTarget[];
    sending: boolean;
    fileLimit: boolean;
    editor: HTMLFieldSetElement | undefined;
    target: string;
    compose: string;
    environment: string;
    source: Source;
    fromRepository: boolean;
    applicationId: string;
    pull: boolean;
    keepPrevious: boolean;
    syntax: ComposeCheck | null;
  }

  let { calls, targets, sending, fileLimit, editor = $bindable(), target = $bindable(), compose = $bindable(),
    environment = $bindable(), source = $bindable(), fromRepository = $bindable(), applicationId = $bindable(),
    pull = $bindable(), keepPrevious = $bindable(), syntax = $bindable() }: Props = $props();
</script>

<fieldset disabled={sending} class="fields" bind:this={editor}>
  <label class="field">Target device
    <Select bind:value={target}>
      <option value="" disabled>Choose a device</option>
      {#each targets as option (option.id)}<option value={option.id}>{option.name}</option>{/each}
    </Select>
  </label>
  <div class="source" role="radiogroup" aria-label="Source">
    <label><input type="radio" bind:group={fromRepository} value={false} /> Paste a file</label>
    <label><input type="radio" bind:group={fromRepository} value={true} /> From a repository</label>
  </div>
  {#if fromRepository}
    <RepositorySource {calls} bind:source />
    <details open={environment !== ''}>
      <summary>Environment file</summary>
      <label class="field">Variables
        <textarea rows="4" placeholder="NAME=value" spellcheck={false} autocapitalize="none" autocomplete="off" bind:value={environment}></textarea>
      </label>
    </details>
  {:else}
    <ComposeEditor calls={calls} bind:compose bind:environment bind:syntax tooLarge={fileLimit} />
  {/if}
  <details open={applicationId !== ''}>
    <summary>Update an existing application</summary>
    <label class="field">Application ID
      <Input bind:value={applicationId} />
    </label>
    <label><input type="checkbox" bind:checked={pull} /> Pull images again</label>
    <label><input type="checkbox" bind:checked={keepPrevious} /> Keep the previous version</label>
  </details>
  {#if fileLimit}<p role="alert">Use up to 256 KiB for Compose and 64 KiB for the environment file.</p>{/if}
</fieldset>

<style>
  .fields,
  .field {
    display: grid;
    gap: var(--space-2);
  }

  .fields {
    min-inline-size: 0;
    padding: 0;
    border: 0;
  }

  summary {
    margin-block: var(--space-3) var(--space-2);
    color: var(--text-secondary);
    cursor: pointer;
  }

  .source {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--space-2);
  }
</style>
