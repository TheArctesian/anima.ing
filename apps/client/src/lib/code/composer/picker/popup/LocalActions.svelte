<script lang="ts">
  import { onDestroy } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { Choice, Model } from '../catalogue';

  const { model, value, onCode, close, canHandoff }: { canHandoff: boolean; model: Model; value: Choice; onCode: (runner: 'codex' | 'claude_code', checked: string) => void; close: () => void } = $props();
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
      const checked = model.id;
      const { runningLocal, localRunner } = value;
      const supported = await model.local?.check?.(codex);
      if (!active || runningLocal !== value.runningLocal || localRunner !== value.localRunner) return;
      if (supported) onCode(codex ? 'codex' : 'claude_code', checked);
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
  {#if !model.local?.check}
    <FormButton size="sm" tone="primary" onclick={() => { close(); model.local?.chat(); }}>Use in Chat</FormButton>
  {:else}
    <FormButton size="sm" onclick={() => { close(); model.local?.chat(); }}>Open in Chat</FormButton>
    <p>Chat keeps your Code draft separate.</p>
    {#if !value.runningLocal || value.localRunner === 'claude_code'}
      <FormButton size="sm" tone="primary" disabled={checking} onclick={() => void code()}>Use in Claude Code</FormButton>
    {/if}
    {#if !value.runningLocal || value.localRunner === 'codex'}
      <FormButton size="sm" disabled={checking} onclick={() => void code(true)}>Use in Codex</FormButton>
    {/if}
    {#if value.runningLocal && canHandoff}
      <FormButton size="sm" disabled={checking} onclick={() => void code(value.localRunner !== 'codex')}>
        Continue in {value.localRunner === 'codex' ? 'Claude Code' : 'Codex'}…
      </FormButton>
      <p>Review visible messages in a new supervised draft before sending. This thread stays separate.</p>
    {/if}
    {#if failed}
      <p role="alert">Tool check failed. Check {api} API support or use Chat.</p>
    {:else if checking}
      <p role="status">Checking {api} tools. The model may need to load…</p>
    {:else}
      <p>{value.runningLocal ? '“Use” switches the next turn and shares this history with the selected model.' : 'Checks tools before starting a supervised session.'}</p>
    {/if}
    {#if value.localRunner !== 'codex' || canHandoff}<p>Anthropic doesn’t support local models in Claude Code. Updates may break this setup.</p>{/if}
  {/if}
</section>

<style>
  section {
    box-sizing: border-box;
    display: flex;
    flex: none;
    flex-direction: column;
    gap: var(--space-1);
    inline-size: calc(var(--code-composer-picker-effort) + var(--space-12));
    padding: var(--space-3);
    overflow: auto;
    border-inline-start: var(--border-thin) solid var(--code-composer-picker-line);
    font-size: var(--code-text-body);
  }

  section > * { flex-shrink: 0; }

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
