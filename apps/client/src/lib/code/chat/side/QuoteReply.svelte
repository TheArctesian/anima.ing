<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { DraftContext } from '../../composer/context/context';

  const { quote, side, onAdd }: {
    quote: Extract<DraftContext, { kind: 'quoted-turn' }>;
    side: boolean;
    onAdd: (quote: DraftContext, destination: 'main' | 'side') => boolean;
  } = $props();
  let expanded = $state(false);
  let problem = $state(false);
  let opener = $state<HTMLElement>();

  function add(destination: 'main' | 'side'): void {
    if (onAdd(quote, destination)) {
      expanded = false;
      problem = false;
      opener?.focus();
    } else {
      problem = true;
    }
  }
</script>

<details bind:open={expanded}>
  <summary bind:this={opener}>Quote reply</summary>
  {#if expanded}
    <p>{quote.sourceTitle}</p>
    <blockquote>{quote.text}</blockquote>
    <div class="actions">
      <FormButton size="sm" onclick={() => add('main')}>Quote in Code draft</FormButton>
      {#if side}<FormButton size="sm" onclick={() => add('side')}>Quote in Side Chat draft</FormButton>{/if}
    </div>
    {#if problem}<p role="alert">The selected draft could not accept this reply.</p>{/if}
  {/if}
</details>

<style>
  details { min-inline-size: 0; font-size: var(--code-text-meta); }
  summary { inline-size: fit-content; cursor: pointer; color: var(--code-quiet-text); }
  p, blockquote { margin: var(--space-2) 0; overflow-wrap: anywhere; }
  blockquote { max-block-size: 10rem; overflow: auto; white-space: pre-wrap; }
  .actions { display: flex; flex-wrap: wrap; gap: var(--space-1); }
</style>
