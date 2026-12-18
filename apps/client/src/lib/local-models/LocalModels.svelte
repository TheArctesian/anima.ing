<script lang="ts">
  import { onMount } from 'svelte';
  import { endpoints, type PortRequest, type Ports } from '$lib/desktop/model-chat/endpoints';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import SettingRow from '$lib/settings/SettingRow.svelte';

  const { origin }: { origin: string } = $props();
  let ports = $state<Ports>();
  let field = $state('');
  let review = $state<number>();
  let busy = $state(false);
  let error = $state('');
  const port = $derived(Number(field));
  const invalid = $derived(!/^[1-9]\d{3,4}$/.test(field) || port < 1024 || port > 65535);
  const known = $derived([1234, 11434, ...ports?.saved ?? [], ...ports?.environment ?? []].includes(port));

  async function change(input: PortRequest): Promise<void> {
    busy = true;
    error = '';
    try {
      ports = await endpoints(origin, input);
      field = '';
      review = undefined;
    } catch (cause) {
      error = typeof cause === 'string' ? cause : 'Could not access local model settings.';
    } finally {
      busy = false;
    }
  }

  onMount(() => { void change({ action: 'read' }); });
</script>

<SettingRow label="Built-in servers">
  {#snippet hint()}<p class="hint">Anima checks these servers automatically on this computer.</p>{/snippet}
  Ollama · 11434<br />LM Studio · 1234
</SettingRow>

{#each ports?.environment ?? [] as number (number)}
  <SettingRow label="127.0.0.1:{number}">
    {#snippet hint()}<p class="hint">Set by ANIMA_LOCAL_MODEL_PORTS. Edit the environment and restart to change it.</p>{/snippet}
    Environment
  </SettingRow>
{/each}

{#each ports?.saved ?? [] as number (number)}
  <SettingRow label="127.0.0.1:{number}">
    {#snippet hint()}<p class="hint">{ports?.environment.includes(number) ? 'Removing this entry leaves the environment setting active.' : 'Trusted for Chat and Code on this computer.'}</p>{/snippet}
    <FormButton disabled={busy} aria-label="Remove port {number}" onclick={() => change({ action: 'remove', port: number })}>Remove</FormButton>
  </SettingRow>
{/each}

<SettingRow label="OpenAI-compatible server" for={review === undefined && ports ? 'local-model-port' : undefined} stacked>
  {#snippet hint()}<p class="hint">Use a local server on 127.0.0.1. Save up to eight ports from 1024 to 65535. Refresh the model picker after changes.</p>{/snippet}
  {#snippet message()}<p role="alert">{error || (field && invalid ? 'Enter a port from 1024 to 65535.' : known ? 'This port is already configured.' : '')}</p>{/snippet}
  {#if !ports}
    <FormButton disabled={busy} onclick={() => change({ action: 'read' })}>{busy ? 'Loading…' : 'Retry'}</FormButton>
  {:else if review !== undefined}
    {@const selected = review}
    <div class="review">
      <p>Trust 127.0.0.1:{selected} for all hubs on this computer? Anima will check for models here. When selected, a server running as you on this port can receive prompts, files and code. It could forward them elsewhere.</p>
      <div class="actions">
        <FormButton disabled={busy} onclick={() => { review = undefined; error = ''; }}>Cancel</FormButton>
        <FormButton tone="primary" busy={busy} onclick={() => change({ action: 'add', port: selected, confirmed: true })}>Trust and add</FormButton>
      </div>
    </div>
  {:else if ports.saved.length >= 8}
    Remove a saved port to add another.
  {:else}
    <div class="actions">
      <Input id="local-model-port" placeholder="8080" inputmode="numeric" bind:value={field} disabled={busy} />
      <FormButton disabled={busy || invalid || known} onclick={() => { review = port; error = ''; }}>Review port</FormButton>
    </div>
  {/if}
</SettingRow>

<style>
  .review {
    display: grid;
    gap: var(--space-3);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
</style>
