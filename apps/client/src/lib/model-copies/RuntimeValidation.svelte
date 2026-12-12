<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { ModelCopy, RuntimeCombination } from './api';
  import { reasonWords } from './rows';
  import type { CopiesStore } from './store.svelte';

  const { copy, store }: { copy: ModelCopy; store: CopiesStore } = $props();
  const title = $props.id();
  let combination = $state.raw<RuntimeCombination | null>(null);
  let readProblem = $state('');
  let reading = $state(false);
  let refusal = $state('');
  let asking = $state(false);
  const inProgress = $derived(copy.state === 'VALIDATING');
  const ready = $derived(copy.load?.state === 'READY' || copy.load?.state === 'ACTIVE');
  const observed = $derived(combination?.state === copy.state ? combination : null);
  const status = $derived.by(() => {
    if (inProgress) return 'Validating';
    if (copy.state === 'VALIDATED') return 'Passed';
    if (copy.reason === 'runtime_changed') return 'Runtime changed';
    if (reading) return 'Reading runtime result';
    if (readProblem !== '') return 'Result unavailable';
    if (observed === null) return 'No recorded validation';
    return copy.reason === null ? 'Result unavailable' : 'Failed';
  });

  async function read(id: string, deviceId: string, state: ModelCopy['state'], reason: string | null): Promise<void> {
    reading = true;
    const result = await store.combination(id, deviceId);
    if (copy.id !== id || copy.place.id !== deviceId || copy.state !== state || copy.reason !== reason) return;
    combination = result.ok ? result.value : null;
    readProblem = result.ok ? '' : result.error.message;
    reading = false;
  }

  $effect(() => void read(copy.id, copy.place.id, copy.state, copy.reason));

  async function validate(): Promise<void> {
    asking = true;
    refusal = '';
    const result = await store.validateCopy(copy.id);
    if (!result.ok) refusal = result.error.message;
    asking = false;
  }
</script>

<section aria-labelledby={title}>
  <header>
    <div><h4 id={title}>Runtime validation</h4><p role="status">{status}</p></div>
    <FormButton size="sm" busy={asking || inProgress} disabled={!ready} onclick={() => void validate()}>Validate runtime</FormButton>
  </header>
  {#if copy.state === 'DOWNLOADED' && copy.reason !== null && copy.reason !== 'runtime_changed'}
    <p class="failure">{reasonWords(copy.reason)}</p>
  {:else}
    <p class="hint">The machine sends a fixed request to this copy’s runtime.</p>
  {/if}
  {#if refusal !== ''}<p class="failure" role="alert">{refusal}</p>{/if}
  {#if readProblem !== ''}
    <p class="failure" role="alert">{readProblem} <FormButton size="sm" onclick={() => void read(copy.id, copy.place.id, copy.state, copy.reason)}>Read again</FormButton></p>
  {:else if observed !== null}
    <dl>
      <div><dt>Runtime</dt><dd>{observed.runtime ?? 'Unknown'}</dd></div>
      <div><dt>Version</dt><dd>{observed.version ?? 'Unknown'}</dd></div>
      <div><dt>Backend</dt><dd>{observed.backend ?? 'Unknown'}</dd></div>
      {#if observed.validatedAt !== null && observed.validatedAt !== undefined}
        <div><dt>{copy.state === 'VALIDATED' ? 'Passed at' : 'Previous pass'}</dt><dd><time datetime={observed.validatedAt}>{new Date(observed.validatedAt).toLocaleString()}</time></dd></div>
      {/if}
    </dl>
  {/if}
  {#if !ready && !inProgress}<p class="hint">Load this copy before validating it.</p>{/if}
</section>

<style>
  section {
    display: grid;
    gap: var(--space-2);
    min-inline-size: 0;
    padding: var(--space-3) var(--space-1) var(--space-2);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    font-size: var(--text-sm);
  }

  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
  }

  h4, p { margin: 0; }

  h4 { font-size: var(--text-sm); font-weight: var(--weight-medium); }

  dl {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 8rem), 1fr));
    gap: var(--space-2) var(--space-3);
    margin: 0;
  }

  dd { margin: 0; overflow-wrap: anywhere; }

  dt, .hint { color: var(--text-secondary); }

  .failure { color: var(--status-down-text); }
</style>
