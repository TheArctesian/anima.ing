<script module lang="ts">
  import type { ProjectScript } from '$lib/agent-threads/workspace/execution/project-scripts';
  import type { WorkflowStep } from '$lib/agent-threads/workspace/execution/workflows';

  export type WorkflowConfirmation =
    | { readonly kind: 'run'; readonly id: string; readonly step: WorkflowStep; readonly session: string; readonly script: ProjectScript }
    | { readonly kind: 'continue'; readonly id: string; readonly step: WorkflowStep; readonly session: string };
</script>

<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';

  interface Props {
    confirmation: WorkflowConfirmation | undefined;
    busy: boolean;
    worktree: string;
    returnTo: () => HTMLButtonElement | undefined;
    onClose: () => void;
    onConfirm: () => void;
  }

  const { confirmation, busy, worktree, returnTo, onClose, onConfirm }: Props = $props();
</script>

<Modal open={confirmation !== undefined} title={confirmation?.kind === 'run' ? `Run ${confirmation.step.draft.name}?` : 'Continue after an unconfirmed step?'}
  {returnTo} {onClose}>
  {#if confirmation?.kind === 'run'}
    <p>Worktree <code>{worktree}</code></p>
    <pre>{confirmation.script.command}</pre>
  {:else if confirmation !== undefined}
    <p>Check the worktree for changes from {confirmation.step.draft.name}. Continuing unlocks the next step.</p>
    <p>Session <code>{confirmation.session}</code></p>
  {/if}
  {#snippet footer()}
    <FormButton disabled={busy} onclick={onClose}>Cancel</FormButton>
    <FormButton tone="primary" {busy} onclick={onConfirm}>{confirmation?.kind === 'run' ? 'Run step' : 'Continue workflow'}</FormButton>
  {/snippet}
</Modal>

<style>
  pre, code { overflow-wrap: anywhere; }
  pre {
    margin-block: var(--space-3);
    padding: var(--space-3);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    white-space: pre-wrap;
  }
</style>
