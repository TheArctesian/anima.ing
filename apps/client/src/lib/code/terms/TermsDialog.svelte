<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import { AGENT_NAMES, TERMS_COPY, checkedOn, sharedWith } from './copy';
  import type { TermsQuestion } from './gate.svelte';

  const { question }: { question: TermsQuestion } = $props();
  const terms = $derived(question.terms);
  const name = $derived(AGENT_NAMES[terms.program]);
  const copy = $derived(TERMS_COPY[terms.program]);
  let busy = $state(false);
  let problem = $state('');

  async function confirm(): Promise<void> {
    if (busy) return;
    busy = true;
    problem = '';
    const error = await question.answer(true);
    busy = false;
    if (error === null) question.done(true);
    else problem = error.message;
  }

  /** "Not now" starts nothing, also when the hub could not record it. */
  function notNow(): void {
    if (busy) return;
    void question.answer(false);
    question.done(false);
  }
</script>

<!-- The one-time terms confirmation (THR-233; mockup provider-terms-warnings, frame 3). -->
<Modal open solid reflow title="Use {name} on {question.place}?" onClose={notNow} closeOnScrim={false}>
  <p>{copy.lead}</p>
  <p class="shared">{sharedWith(terms.program, terms.vendor)}</p>
  <div>
    <p>Please confirm that:</p>
    <ul>{#each copy.confirms as line (line)}<li>{line}</li>{/each}</ul>
  </div>
  {#each copy.notes as note (note)}<p class="note">{note}</p>{/each}
  <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the page of the vendor's terms, not a route of this app -->
  <p><a href={terms.url} target="_blank" rel="noreferrer">{terms.vendor}’s terms (checked {checkedOn(terms.checkedOn)})</a></p>
  {#if problem}<p role="alert">{problem}</p>{/if}
  {#snippet footer()}
    <FormButton onclick={notNow} disabled={busy}>Not now</FormButton>
    <FormButton tone="primary" onclick={() => void confirm()} {busy}>Confirm</FormButton>
  {/snippet}
</Modal>

<style>
  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
    line-height: var(--leading-normal);
  }

  .shared {
    color: var(--text);
    font-weight: var(--weight-medium);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: var(--space-1) 0 0;
    padding-inline-start: var(--space-5);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    line-height: var(--leading-normal);
  }

  a {
    color: var(--accent);
  }

  [role='alert'] {
    color: var(--text);
  }
</style>
