<script lang="ts">
  import { untrack } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { Details, Entry } from './catalog';

  const { entry, asked, change, remove, problem, close }: {
    entry: Entry; asked: 'rename' | 'delete' | null;
    change: (changes: Partial<Details>) => boolean; remove: () => boolean; problem: string; close: () => void;
  } = $props();
  let title = $state('');
  let folder = $state('');
  let failed = $state(false);
  const form = $props.id();

  $effect(() => {
    if (asked === null) return;
    untrack(() => {
      title = entry.title;
      folder = entry.details.folder;
      failed = false;
    });
  });

  function save(event: SubmitEvent): void {
    event.preventDefault();
    failed = !change({ title: title.trim(), folder: folder.trim() });
    if (!failed) close();
  }

  function confirm(): void {
    failed = !remove();
    if (!failed) close();
  }
</script>

<Modal open={asked === 'rename'} title="Rename or move chat" preset="sm" onClose={close}>
  <form id={form} onsubmit={save}>
    <label>Title<input data-autofocus bind:value={title} maxlength="120" /></label>
    <label>Folder<input bind:value={folder} maxlength="60" placeholder="No folder" /></label>
    {#if failed}<p role="alert">{problem}</p>{/if}
  </form>
  {#snippet footer()}
    <FormButton onclick={close}>Cancel</FormButton>
    <FormButton type="submit" {form} tone="primary" disabled={!title.trim()}>Save</FormButton>
  {/snippet}
</Modal>

<Modal open={asked === 'delete'} title="Delete this chat?" preset="sm" onClose={close}>
  <p>Delete “{entry.title}” and its draft from this computer? This cannot be undone.</p>
  {#if failed}<p role="alert">{problem}</p>{/if}
  {#snippet footer()}
    <FormButton data-autofocus onclick={close}>Cancel</FormButton>
    <FormButton tone="danger" onclick={confirm}>Delete chat</FormButton>
  {/snippet}
</Modal>

<style>
  form,
  label {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  form { gap: var(--space-3); }

  input {
    padding: var(--space-2);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    color: var(--text);
    font: inherit;
  }

  input:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
  }

  p { overflow-wrap: anywhere; }
  [role='alert'] { color: var(--status-down-text); }
</style>
