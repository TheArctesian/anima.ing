<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import ConfirmModal from '$lib/forms/modal/ConfirmModal.svelte';
  import type { HubResult } from '$lib/hub/hub';
  import ModelChoice from './ModelChoice.svelte';
  import type { ModelProviders } from './providers.svelte';
  import { type ModelProvider, offeredWords, placeWords } from './services';

  const { providers, provider }: { providers: ModelProviders; provider: ModelProvider } = $props();
  let choosing = $state(false);
  let leaving = $state(false);
  const none = $derived(provider.models.length === 0);

  async function then<T>(change: Promise<HubResult<T>>): Promise<HubResult<T>> {
    const answer = await change;
    if (answer.ok) {
      choosing = false;
      leaving = false;
      await providers.load();
    }
    return answer;
  }
</script>

<li>
  <div class="line">
    <div class="words">
      <strong>{provider.name}</strong>
      <p>{placeWords(provider)}{offeredWords(provider.models.length)}</p>
    </div>
    {#if !choosing && !none}<FormButton size="sm" onclick={() => { choosing = true; }}>Choose models</FormButton>{/if}
    <FormButton size="sm" tone="ghost" aria-label="Disconnect {provider.name}" onclick={() => { leaving = true; }}>Disconnect</FormButton>
  </div>
  {#if choosing || none}
    <ModelChoice api={providers.api} {provider} onsave={(models) => then(providers.api.offer(provider.name, models))} oncancel={none ? undefined : () => { choosing = false; }} />
  {:else}
    <ul>{#each provider.models as model (model)}<li><code>{provider.name}/{model}</code></li>{/each}</ul>
  {/if}
</li>

<ConfirmModal
  open={leaving}
  title="Disconnect {provider.name}"
  body="Your programs lose these models. The key works until you delete it at the provider."
  confirmLabel="Disconnect"
  onCancel={() => { leaving = false; }}
  onConfirm={() => then(providers.api.disconnect(provider.name))}
/>

<style>
  li {
    display: grid;
    gap: var(--space-3);
  }

  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .words {
    flex: 1 1 calc(var(--space-16) * 2);
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  strong {
    font-weight: var(--weight-medium);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  ul {
    display: grid;
    gap: var(--space-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  code {
    color: var(--text-secondary);
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }
</style>
