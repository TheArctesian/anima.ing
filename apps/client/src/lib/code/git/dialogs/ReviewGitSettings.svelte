<script lang="ts">
  import type { CommitStatus } from '$lib/agent-threads/workspace/git-write';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';

  const { action, status, busy, idle, problem, onAccept, onClose }: {
    action: 'committing' | 'pushing';
    status: CommitStatus;
    busy: boolean;
    idle: boolean;
    problem: string | undefined;
    onAccept: () => void;
    onClose: () => void;
  } = $props();
</script>

<Modal open solid title="Review Git settings" {onClose} preset="md">
  {#if status.digest === undefined}
    <p>Anima could not verify these settings. Cancel and review them again before {action}.</p>
  {:else}
    <p>Accept the new identity, destination or hook settings before {action}.</p>
  {/if}
  <ul>{#each status.settings as setting (setting)}<li><code>{setting}</code></li>{/each}</ul>
  {#if problem !== undefined}<p role="alert">{problem}</p>{/if}
  {#snippet footer()}
    <!-- The dialog mounts while status is still busy. Keep Cancel focusable so Accept never gets initial focus. -->
    <FormButton aria-disabled={busy} onclick={onClose}>Cancel</FormButton>
    <FormButton tone="primary" {busy} disabled={!idle || status.digest === undefined} onclick={onAccept}>Accept settings</FormButton>
  {/snippet}
</Modal>

<style>
  ul { overflow-wrap: anywhere; }
</style>
