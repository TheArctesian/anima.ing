<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { Model } from '../catalogue';
  import { suggestLocal, type CodeDraft } from './suggest';

  const { draft, models, highlight, onPick }: {
    draft: CodeDraft;
    models: readonly Model[];
    highlight: string | undefined;
    onPick: (model: Model) => void;
  } = $props();
  let asked = $state(false);
  const suggestion = $derived(asked ? suggestLocal(draft, models) : undefined);

  function suggest(): void {
    asked = true;
    if (suggestion) onPick(suggestion.model);
  }
</script>

{#if draft.prompt.trim() || draft.context.length || draft.attachments.length}
  <FormButton size="sm" onclick={suggest}>Suggest for this draft</FormButton>
  {#if asked && !suggestion}
    <p role="status">No Ollama or LM Studio match with reported tools and enough context. Choose manually.</p>
  {:else if suggestion && suggestion.model.id === highlight}
    <p role="status">{suggestion.model.label} · {suggestion.reason}</p>
  {/if}
{/if}

<style>
  p {
    margin: var(--space-1) var(--space-2);
    overflow-wrap: anywhere;
    color: var(--text-secondary);
    font-size: var(--code-text-meta);
  }
</style>
