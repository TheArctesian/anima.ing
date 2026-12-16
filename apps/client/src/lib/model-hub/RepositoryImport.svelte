<script lang="ts">
  import { tick, untrack } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { HubResult } from '$lib/hub/hub';
  import type { LibraryStore } from '$lib/model-library/store.svelte';
  import type { SourcePolicy } from './api';
  import type { HubStore } from './store.svelte';

  const { store, library, initialRepository, onClose }: { store: HubStore; library: LibraryStore; initialRepository: string; onClose: () => void } = $props();
  const formId = $props.id();
  const PART = /^[A-Za-z0-9_-][A-Za-z0-9._-]{0,95}$/;
  const NAME = /^[a-z0-9][a-z0-9._-]{0,63}$/;

  let repository = $state(untrack(() => initialRepository));
  let name = $state('');
  let policy = $state.raw<HubResult<SourcePolicy> | null>(null);
  let review = $state.raw<{ repository: string; name?: string; organisation: string } | null>(null);
  let problem = $state('');
  let imported = $state('');
  let sending = $state(false);
  let reviewHeading = $state<HTMLHeadingElement>();
  const approved = $derived(review !== null && policy?.ok === true && policy.value.organisations.some(
    (organisation) => organisation.toLowerCase() === review?.organisation.toLowerCase(),
  ));

  async function readPolicy(): Promise<void> {
    policy = null;
    policy = await store.sourcePolicy();
  }

  $effect(() => { void readPolicy(); });

  async function begin(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const [organisation, project, ...other] = repository.trim().split('/');
    if (organisation === undefined || project === undefined || other.length > 0 || !PART.test(organisation) || !PART.test(project)) {
      problem = 'Enter a Hugging Face repository as organisation/name.';
      return;
    }
    const modelName = name.trim();
    if (modelName !== '' && !NAME.test(modelName)) {
      problem = 'Use up to 64 lower-case letters, digits, dots, dashes or underscores for the model name.';
      return;
    }
    problem = '';
    review = { organisation, repository: `${organisation}/${project}`, name: modelName || undefined };
    await tick();
    reviewHeading?.focus();
  }

  async function save(): Promise<void> {
    if (sending || review === null || policy?.ok !== true) return;
    sending = true;
    problem = '';
    const result = await store.add(review.repository, !approved, review.name);
    sending = false;
    if (result === null) {
      problem = store.refusal;
      return;
    }
    imported = result;
    void library.load();
  }

  function close(): void {
    if (!sending) onClose();
  }
</script>

<Modal open solid title="Add a repository" preset="md" icon="carbon:add" onClose={close}>
  {#if imported !== ''}
    <p role="status">Saved library model <strong>{imported}</strong>. No machine download was queued.</p>
  {:else if review === null}
    <form id={formId} onsubmit={(event) => void begin(event)}>
      <label>Hugging Face repository<Input bind:value={repository} placeholder="organisation/name" maxlength={193} required /></label>
      <label>Library name (optional)<Input bind:value={name} maxlength={64} /></label>
    </form>
  {:else}
    <div class="review">
      <h3 tabindex="-1" bind:this={reviewHeading}>{review.repository}</h3>
      {#if review.name !== undefined}<p>Library name <strong>{review.name}</strong></p>{/if}
      {#if policy === null}
        <p role="status">Reading source policy…</p>
      {:else if !policy.ok}
        <p role="alert">{policy.error.message}</p>
        <FormButton size="sm" onclick={() => void readPolicy()}>Read source policy again</FormButton>
      {:else if approved}
        <p><strong>Approved source</strong></p>
        {#if policy.value.publisherApproval === 'BASE_MODEL'}<p>The Hub can approve the base model’s publisher under its current policy.</p>{/if}
      {:else}
        <p class="warning" role="note"><strong>Unapproved source.</strong> A model from {review.organisation} may be unsafe to load. Continue only if you trust the publisher.</p>
      {/if}
      <p>The Hub reads repository metadata and may fetch small files to compute missing hashes. Existing variants with matching model names and tags are replaced. A machine download is a separate action.</p>
      {#if policy?.ok}
        <details><summary>Approved organisations</summary><p>{policy.value.organisations.length === 0 ? 'None' : policy.value.organisations.join(', ')}</p></details>
      {/if}
    </div>
  {/if}
  {#if problem !== ''}<p class="warning" role="alert">{problem}</p>{/if}
  {#snippet footer()}
    {#if imported !== ''}
      <FormButton onclick={close}>Done</FormButton>
    {:else if review === null}
      <FormButton onclick={close}>Cancel</FormButton>
      <FormButton type="submit" form={formId} tone="primary">Review repository</FormButton>
    {:else}
      <FormButton disabled={sending} onclick={() => { problem = ''; review = null; }}>Back</FormButton>
      <FormButton tone={policy?.ok === true && !approved ? 'danger' : 'primary'} busy={sending} disabled={policy?.ok !== true} onclick={() => void save()}>
        {policy?.ok === true && !approved ? 'Add unapproved repository' : 'Add to library'}
      </FormButton>
    {/if}
  {/snippet}
</Modal>

<style>
  form, label, .review {
    display: grid;
    gap: var(--space-2);
  }

  form { gap: var(--space-4); }

  .review { gap: var(--space-3); }

  h3, p { margin: 0; overflow-wrap: anywhere; }

  h3 { justify-self: start; }

  .warning { color: var(--status-warning-text); }
</style>
