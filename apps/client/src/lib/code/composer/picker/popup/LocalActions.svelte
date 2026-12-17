<script lang="ts">
  import { onDestroy } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { Model } from '../catalogue';

  const { model, onCode, close }: { model: Model; onCode: () => void; close: () => void } = $props();
  let panel: HTMLElement;
  let checking = $state(false);
  let failed = $state(false);
  let active = true;
  onDestroy(() => { active = false; });

  export function focus(): void {
    panel.querySelector('button')?.focus();
  }

  async function code(): Promise<void> {
    if (checking) return;
    checking = true;
    failed = false;
    try {
      const supported = await model.local?.check();
      if (!active) return;
      if (supported) onCode();
      else failed = true;
    } catch {
      failed = true;
    } finally {
      checking = false;
    }
  }
</script>

<section bind:this={panel} aria-label="Local model">
  <strong title={model.label}>{model.label}</strong>
  <FormButton size="sm" onclick={() => { close(); model.local?.chat(); }}>Open in Chat</FormButton>
  <p>Chat keeps your Code draft separate.</p>
  <FormButton size="sm" tone="primary" disabled={checking} onclick={() => void code()}>{checking ? 'Checking tools…' : 'Use in Code'}</FormButton>
  {#if failed}
    <p role="alert">Tool check failed. Check the runtime’s Messages API and tool support, or use Chat.</p>
  {:else if checking}
    <p role="status">Loading the model and testing a tool call…</p>
  {:else}
    <p>Tests tool calling first. Starts with supervised project tools.</p>
  {/if}
  <p>Anthropic doesn’t support local models in Claude Code. Updates may break this setup.</p>
</section>

<style>
  section {
    box-sizing: border-box;
    display: flex;
    flex: none;
    flex-direction: column;
    gap: var(--space-2);
    inline-size: var(--code-composer-picker-effort);
    padding: var(--space-3);
    overflow: auto;
    border-inline-start: var(--border-thin) solid var(--code-composer-picker-line);
    font-size: var(--code-text-body);
  }

  strong {
    overflow: hidden;
    flex: none;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--code-text-meta);
  }

  [role='alert'] { color: var(--status-down-text); }

  @media (width < 40rem) {
    section { flex: auto; inline-size: 100%; }
  }
</style>
