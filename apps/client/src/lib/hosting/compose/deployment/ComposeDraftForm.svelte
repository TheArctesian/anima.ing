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
  const selected = $derived(targets.find((choice) => choice.id === target));
</script>

<fieldset disabled={sending} class="fields" bind:this={editor}>
  <div class="destination">
    <label class="field">Target device
      <Select bind:value={target}>
        <option value="" disabled>Choose a device</option>
        {#each targets as option (option.id)}<option value={option.id}>{option.name}</option>{/each}
      </Select>
    </label>
    <div class="field">
      <span id="compose-source">Source</span>
      <div class="source" role="radiogroup" aria-labelledby="compose-source">
        <label><input type="radio" bind:group={fromRepository} value={false} /> Paste a file</label>
        <label><input type="radio" bind:group={fromRepository} value={true} /> From a repository</label>
      </div>
    </div>
  </div>
  {#if fromRepository}
    <RepositorySource {calls} bind:source />
    <details open={environment !== ''}>
      <summary>Environment file{environment !== '' ? ' · Attached' : ''}</summary>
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
  {#if fromRepository && selected && source.repository && source.ref.trim() && source.path.trim()}
    <section aria-label="Review repository deployment">
      <h3>Review deployment</h3>
      <dl>
        <dt>Target device</dt>
        <dd>{selected.name} <code>{selected.id}</code></dd>
        <dt>Application</dt>
        <dd>{applicationId.trim() || 'New application'}</dd>
        <dt>Repository ID</dt>
        <dd>{source.repository}</dd>
        <dt>Revision and file</dt>
        <dd><code>{source.ref.trim()} · {source.path.trim()}</code></dd>
        <dt>Follow the branch</dt>
        <dd>{source.follow === 'AUTO' ? 'Automatic' : source.follow === 'REVIEW' ? 'Review changes' : 'Pinned'}</dd>
        <dt>Environment file</dt>
        <dd>{environment === '' ? 'None' : 'Attached'}</dd>
      </dl>
    </section>
  {/if}
  {#if fileLimit}<p role="alert">Use up to 256 KiB for Compose and 64 KiB for the environment file.</p>{/if}
</fieldset>

<style>
  section {
    background: var(--surface-sunken);
    padding: var(--space-4);
    border-radius: var(--radius-md);
    overflow-wrap: anywhere;
  }
  h3 { margin: 0 0 var(--space-3); font-size: var(--text-md); }
  dl { display: grid; grid-template-columns: minmax(0, 35%) minmax(0, 1fr); gap: var(--space-2); margin: 0; }
  dt { color: var(--text-secondary); }
  dd { margin: 0; }
  code { font-family: var(--font-mono); }
  .destination {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 15rem), 1fr));
    align-items: end;
    gap: var(--space-3);
    padding-block-end: var(--space-4);
    border-block-end: var(--border-thin) solid var(--border-subtle);
  }

  .fields,
  .field {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-2);
    min-inline-size: 0;
    font-size: var(--text-sm);
  }

  .fields {
    padding: 0;
    margin: 0;
    border: 0;
    gap: var(--space-3);
  }

  details {
    display: grid;
    gap: var(--space-2);
  }

  summary {
    cursor: pointer;
    color: var(--text-secondary);
  }

  details[open] summary { margin-block-end: var(--space-2); }

  textarea {
    padding: var(--space-3);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-sm);
    color: var(--text);
    background: var(--surface-sunken);
    font-family: var(--font-mono);
    resize: vertical;
  }

  .source {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-3);
    align-items: center;
    min-block-size: var(--control-md);
  }

  .source label,
  details > label:not(.field) {
    display: inline-flex;
    gap: var(--space-1);
    align-items: center;
    cursor: pointer;
  }

  details > label:not(.field) {
    margin-block-start: var(--space-2);
    margin-inline-end: var(--space-3);
  }

  input { accent-color: var(--accent); }
</style>
