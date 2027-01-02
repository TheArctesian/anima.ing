<script lang="ts">
  import CopyText from '$lib/forms/copy/CopyText.svelte';
  import type { ModelProviders } from './providers.svelte';
  import ProviderRow from './ProviderRow.svelte';

  const { providers, service }: { providers: ModelProviders; service: string } = $props();
  const mine = $derived(providers.of(service));
</script>

<!-- The accounts of one model provider, and the way to use their models in a program (ITG-017). -->
<ul>{#each mine as provider (provider.name)}<ProviderRow {providers} {provider} />{/each}</ul>
{#if mine.some((each) => each.models.length > 0)}
  <CopyText label="Use them in OpenCode, Pi, Codex or Claude Code" text="anima gateway setup opencode" />
{/if}

<style>
  ul {
    display: grid;
    gap: var(--space-5);
    margin: 0 0 var(--space-4);
    padding: 0;
    list-style: none;
  }
</style>
