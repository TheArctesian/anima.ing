<script lang="ts">
  import { onDestroy } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { Choice, Model } from '../catalogue';

  const { model, value, onCode, close }: { model: Model; value: Choice; onCode: (runner: 'codex' | 'claude_code') => void; close: () => void } = $props();
  let panel: HTMLElement;
  let checking = $state(false);
  let failed = $state(false);
  let api = $state('Messages');
  let active = true;
  onDestroy(() => { active = false; });

  export function focus(): void {
    panel.querySelector('button')?.focus();
  }

  async function code(codex = false): Promise<void> {
    if (checking) return;
    api = codex ? 'Responses' : 'Messages';
    checking = true;
    failed = false;
    try {
      const supported = await model.local?.check(codex);
      if (!active) return;
      if (supported) onCode(codex ? 'codex' : 'claude_code');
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
  {#if model.subLabel}<p>{model.subLabel}</p>{/if}
  <FormButton size="sm" onclick={() => { close(); model.local?.chat(); }}>Open in Chat</FormButton>
  <p>Chat keeps your Code draft separate.</p>
  {#if !value.runningLocal || value.localRunner === 'claude_code'}
    <FormButton size="sm" tone="primary" disabled={checking} onclick={() => void code()}>Use in Claude Code</FormButton>
  {/if}
  {#if !value.runningLocal || value.localRunner === 'codex'}
    <FormButton size="sm" disabled={checking} onclick={() => void code(true)}>Use in Codex</FormButton>
  {/if}
  {#if failed}
    <p role="alert">Tool check failed. Check {api} API support or use Chat.</p>
  {:else if checking}
    <p role="status">Checking {api} tools. The model may need to load…</p>
  {:else}
    <p>{value.runningLocal ? 'Switches the next turn and shares this history with the selected model.' : 'Checks tools before starting a supervised session.'}</p>
  {/if}
  {#if value.localRunner !== 'codex'}<p>Anthropic doesn’t support local models in Claude Code. Updates may break this setup.</p>{/if}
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
    overflow-wrap: anywhere;
    color: var(--text-secondary);
    font-size: var(--code-text-meta);
  }

  [role='alert'] { color: var(--status-down-text); }

  @media (width < 40rem) {
    section { flex: auto; inline-size: 100%; }
  }
</style>
