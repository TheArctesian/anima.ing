<script lang="ts">
  import { tick, untrack } from 'svelte';
  import Disclosure from '$lib/forms/disclosure/Disclosure.svelte';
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
  const errorId = formId + '-error';
  let problem = $state<{ message: string; field?: 'repository' | 'name' } | null>(null);
  let errorMessage = $state<HTMLParagraphElement>();

  async function report(message: string, field?: 'repository' | 'name'): Promise<void> {
    problem = field ? { message, field } : { message };
    await tick();
    errorMessage?.focus({ preventScroll: true });
    errorMessage?.scrollIntoView({ block: 'center' });
  }
  let imported = $state('');
  let sending = $state(false);
  let reviewHeading = $state<HTMLHeadingElement>();
  const approved = $derived(review !== null && policy?.ok === true && policy.value.organisations.some(
    (organisation) => organisation.toLowerCase() === review?.organisation.toLowerCase(),
  ));

  let policyMessage = $state<HTMLParagraphElement>();

  async function readPolicy(event?: MouseEvent): Promise<void> {
    policy = null;
    const result = store.sourcePolicy();
    // The retry button disappears. Keep keyboard focus on the reading, never on Add.
    if (event?.detail === 0) {
      await tick();
      policyMessage?.focus();
    }
    const answer = await result;
    const follow = policyMessage?.matches(':focus');
    policy = answer;
    if (follow) {
      await tick();
      policyMessage?.focus();
    }
  }

  $effect(() => { void readPolicy(); });

  async function begin(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const [organisation, project, ...other] = repository.trim().split('/');
    if (organisation === undefined || project === undefined || other.length > 0 || !PART.test(organisation) || !PART.test(project)) {
      await report('Enter a Hugging Face repository as organisation/name.', 'repository');
      return;
    }
    const modelName = name.trim();
    if (modelName !== '' && !NAME.test(modelName)) {
      await report('Use up to 64 lower-case letters, digits, dots, dashes or underscores for the model name.', 'name');
      return;
    }
    problem = null;
    review = { organisation, repository: `${organisation}/${project}`, name: modelName || undefined };
    await tick();
    reviewHeading?.focus();
    reviewHeading?.scrollIntoView({ block: 'start' });
  }

  async function save(): Promise<void> {
    if (sending || review === null || policy?.ok !== true) return;
    sending = true;
    problem = null;
    const result = await store.add(review.repository, !approved, review.name);
    sending = false;
    if (result === null) {
      await report(store.refusal);
      return;
    }
    imported = result;
    void library.load();
  }

  function keepFieldVisible(): void {
    const field = document.activeElement;
    if (field instanceof HTMLInputElement && field.form?.id === formId) {
      field.scrollIntoView({ block: 'center', inline: 'nearest' });
    }
  }

  function close(): void {
    if (!sending) onClose();
  }
</script>

<svelte:window onresize={keepFieldVisible} />

<Modal open solid reflow title="Add a repository" preset="md" icon="carbon:add" onClose={close}>
  {#if problem}
    <p class="problem" role="alert" id={errorId} tabindex="-1" bind:this={errorMessage}>{problem.message}</p>
  {/if}
  {#if imported !== ''}
    <p role="status">Saved library model <strong>{imported}</strong>. No machine download was queued.</p>
  {:else if review === null}
    <form id={formId} onsubmit={(event) => void begin(event)}>
      <label>Hugging Face repository<Input bind:value={repository} placeholder="organisation/name" maxlength={193} required
        invalid={problem?.field === 'repository'} aria-describedby={problem?.field === 'repository' ? errorId : undefined}
        oninput={() => { if (problem?.field === 'repository') problem = null; }} /></label>
      <label>Library name (optional)<Input bind:value={name} maxlength={64}
        invalid={problem?.field === 'name'} aria-describedby={problem?.field === 'name' ? errorId : undefined}
        oninput={() => { if (problem?.field === 'name') problem = null; }} /></label>
    </form>
  {:else}
    <div class="review">
      <h3 tabindex="-1" bind:this={reviewHeading}>{review.repository}</h3>
      {#if review.name !== undefined}<p>Library name <strong>{review.name}</strong></p>{/if}
      {#if policy === null}
        <p bind:this={policyMessage} role="status" tabindex="-1">Reading source policy…</p>
      {:else if !policy.ok}
        <p bind:this={policyMessage} role="alert" tabindex="-1">{policy.error.message}</p>
        <FormButton size="sm" onclick={readPolicy}>Read source policy again</FormButton>
      {:else if approved}
        <p bind:this={policyMessage} tabindex="-1"><strong>Approved source</strong></p>
        {#if policy.value.publisherApproval === 'BASE_MODEL'}<p>The Hub can approve the base model’s publisher under its current policy.</p>{/if}
      {:else}
        <p bind:this={policyMessage} tabindex="-1" class="warning" role="note"><strong>Unapproved source.</strong> A model from {review.organisation} may be unsafe to load. Continue only if you trust the publisher.</p>
      {/if}
      <p>The Hub reads repository metadata and may fetch small files to compute missing hashes. Existing variants with matching model names and tags are replaced. A machine download is a separate action.</p>
      {#if policy?.ok}
        <Disclosure label="Approved organisations">
          <p>{policy.value.organisations.length === 0 ? 'None' : policy.value.organisations.join(', ')}</p>
        </Disclosure>
      {/if}
    </div>
  {/if}
  {#snippet footer()}
    {#if imported !== ''}
      <FormButton onclick={close}>Done</FormButton>
    {:else if review === null}
      <FormButton onclick={close}>Cancel</FormButton>
      <FormButton type="submit" form={formId} tone="primary">Review repository</FormButton>
    {:else}
      <FormButton disabled={sending} onclick={() => { problem = null; review = null; }}>Back</FormButton>
      <FormButton tone={policy?.ok === true && !approved ? 'danger' : 'primary'} busy={sending} disabled={policy?.ok !== true} onclick={() => void save()}>
        {policy?.ok === true && !approved ? 'Add unapproved repository' : 'Add to library'}
      </FormButton>
    {/if}
  {/snippet}
</Modal>

<style>
  form, label, .review {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    overflow-wrap: anywhere;
    gap: var(--space-2);
  }

  form { gap: var(--space-4); }

  .review { gap: var(--space-3); }

  h3, p { margin: 0; overflow-wrap: anywhere; }

  h3 { justify-self: start; }

  @media (max-width: 36rem), (max-height: 28rem) {
    .review :global(button) {
      min-block-size: var(--target-min-touch);
      block-size: auto;
      white-space: normal;
      overflow-wrap: anywhere;
    }
    form :global(input) { min-block-size: var(--target-min-touch); }
  }

  .problem {
    padding: var(--space-2);
    border-inline-start: var(--border-focus) solid var(--status-warning);
    background: var(--surface-raised);
    border-radius: var(--radius-control);
  }

  .review p:focus-visible, .problem:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }

  /* A phone keyboard can leave no space between the title and the actions.
     Let the whole dialog scroll while editing this form. */
  @media (max-width: 36rem) and (max-height: 28rem) {
    :global(.frame[data-form-reflow]):has(form) {
      overflow-y: auto;
      overscroll-behavior: contain;
      grid-template-rows: minmax(100%, auto);
    }
    :global(.frame[data-form-reflow] > .surface):has(form) { max-block-size: none; }
  }

  /* A short landscape body can fit just a label and a single input. */
  @media (max-height: 28rem) {
    :global(.surface[role="dialog"] > .body):has(form, .review) { mask-image: none; }
  }

  /* Keep the publisher warning legible at both edges of the scrolling review. */
  :global(.surface[role="dialog"] > .body):has(.warning) { mask-image: none; }

  .warning { color: var(--status-warning-text); }
</style>
