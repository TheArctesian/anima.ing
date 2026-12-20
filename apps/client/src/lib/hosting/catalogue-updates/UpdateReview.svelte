<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { CatalogueApplication, CatalogueUpdate } from './api';
  import { diffLines } from './words';

  /**
   * HOST-057 and HOST-068 (task H320): before an update, the notes of each version that it crosses and the change of the
   * recipe files, installed against offered. Never the environment file of the machine: the hub does not hold it.
   */
  const { application, update, machineName, canIgnore, onignore, onClose }: {
    application: CatalogueApplication; update: CatalogueUpdate; machineName: string; canIgnore: boolean;
    onignore: () => Promise<string>; onClose: () => void;
  } = $props();

  let busy = $state(false);
  let problem = $state('');

  async function ignore(): Promise<void> {
    busy = true;
    problem = await onignore();
    busy = false;
    if (problem === '') onClose();
  }
</script>

<Modal open solid title="Update {application.name} to {update.version}" preset="lg" onClose={() => { if (!busy) onClose(); }}>
  <p class="sub">{machineName} · now {application.version}, revision {application.revision}</p>
  {#if update.notes.length > 0}
    <h4>Notes</h4>
    <ul>
      {#each update.notes as note (note.version)}<li><strong>{note.version}</strong> {note.note}</li>{/each}
    </ul>
  {/if}
  <h4>Changes</h4>
  {#each update.changes as change (change.file)}
    <pre class="diff" aria-label="Changes to {change.file}">{#each diffLines(change.diff) as line, index (index)}<span class={line.kind}>{line.text}</span>{/each}</pre>
  {:else}
    <p class="sub">No recipe file changes.</p>
  {/each}
  <p class="sub">Anima does not start this update yet.</p>
  {#if problem !== ''}<p class="problem" role="alert">{problem}</p>{/if}
  {#snippet footer()}
    {#if canIgnore}<FormButton {busy} pendingLabel="Ignoring" title="Hidden until another version comes out" onclick={() => void ignore()}>Ignore</FormButton>{/if}
    <FormButton tone="primary" data-autofocus onclick={onClose}>Close</FormButton>
  {/snippet}
</Modal>

<style>
  h4 { margin: var(--space-4) 0 var(--space-2); font-size: var(--text-md); font-weight: var(--weight-medium); }
  ul { margin: 0; padding-inline-start: var(--space-4); }
  li { margin-block: var(--space-1); }
  .sub { margin: var(--space-2) 0; color: var(--text-secondary); font-size: var(--text-sm); }
  .problem { color: var(--status-down-text); }
  .diff {
    margin: 0 0 var(--space-3);
    padding: var(--space-2) var(--space-3);
    overflow-x: auto;
    background: var(--surface-sunken);
    border-radius: var(--radius-sm);
    font-family: var(--font-mono);
    font-size: var(--text-xs);
    line-height: var(--leading-normal);
  }
  .diff span { display: block; white-space: pre; }
  .file, .hunk { color: var(--text-secondary); }
  .added { background: var(--status-up-tint); color: var(--status-up-text); }
  .removed { background: var(--status-down-wash); color: var(--status-down-text); }
</style>
