<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { Mode } from '$lib/agent-threads/live/run';
  import { fitsHandoff, type LocalHandoff } from './local';

  const { selection, problem, onPrepare, onClose }: { selection: LocalHandoff; problem: string | undefined; onPrepare: () => void; onClose: () => void } = $props();
  const modes: Record<Mode, string> = { ask: 'Ask', accept_edits: 'Accept edits', full_access: 'Full access', plan: 'Plan' };
  const fits = $derived(fitsHandoff(selection.text));
</script>

<Modal open={true} title="Prepare provider handoff" preset="md" {onClose}>
  <dl>
    <dt>From</dt><dd>{selection.title} · Codex ({modes[selection.sourceMode]})</dd>
    <dt>To</dt><dd>Claude Code (Plan)</dd>
    <dt>Worktree on this computer</dt><dd><code>{selection.worktree}</code></dd>
  </dl>
  <p>Only the selected prompt and reply go into the draft. You can edit them before you send.</p>
  {#if fits}<pre>{selection.text}</pre>
  {:else}<p role="status">This turn is too long to transfer. Choose a shorter turn.</p>{/if}
  {#if problem !== undefined}<p role="status">{problem}</p>{/if}
  {#snippet footer()}
    <FormButton tone="ghost" onclick={onClose}>Cancel</FormButton>
    <FormButton disabled={!fits || problem !== undefined} onclick={onPrepare}>Open draft</FormButton>
  {/snippet}
</Modal>

<style>
  dl { display: grid; grid-template-columns: max-content minmax(0, 1fr); gap: var(--space-1) var(--space-3); margin: 0; }
  dd { margin: 0; overflow-wrap: anywhere; }
  pre { max-block-size: 18rem; overflow: auto; white-space: pre-wrap; overflow-wrap: anywhere; font: inherit; }
</style>
