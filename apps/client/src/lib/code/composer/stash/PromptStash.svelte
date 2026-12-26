<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import { onDestroy } from 'svelte';
  import { removePrompt, savePrompt, savedPrompts, type SavedPrompt, type StashScope } from './store';

  const { scope, draft, onInsert }: {
    scope: StashScope;
    draft: string;
    onInsert: (text: string) => boolean;
  } = $props();
  let active = true;
  onDestroy(() => { active = false; });
  let open = $state(false);
  let key = $state<string | null>(null);
  let saved = $state<readonly SavedPrompt[]>([]);
  let busy = $state(false);
  let readFailed = $state(false);
  let notice = $state('');
  let status = $state('');
  let box = $state<HTMLDetailsElement>();

  async function read(): Promise<void> {
    if (!open || busy) return;
    key = null;
    saved = [];
    readFailed = false;
    busy = true;
    notice = '';
    status = '';
    try {
      const current = await scope();
      if (!open || !active) return;
      saved = current === null ? [] : savedPrompts(current);
      key = current;
      if (current === null) notice = 'Sign in to use saved prompts.';
    } catch {
      readFailed = true;
      notice = 'Could not read saved prompts on this device.';
    } finally {
      busy = false;
    }
  }

  function retry(): void {
    box?.querySelector('summary')?.focus();
    void read();
  }

  async function act(action: (key: string) => void, words: string): Promise<void> {
    if (key === null || busy) return;
    const held = key;
    busy = true;
    notice = '';
    status = '';
    try {
      const current = await scope();
      if (!open || !active) return;
      if (current !== held) {
        key = null;
        saved = [];
        notice = 'The signed-in account changed. Reopen saved prompts.';
        return;
      }
      action(held);
      saved = savedPrompts(held);
      status = words;
    } catch (error) {
      notice = error instanceof Error ? error.message : 'Could not update saved prompts.';
    } finally {
      busy = false;
    }
  }

  function prune(row: SavedPrompt): void {
    box?.querySelector('summary')?.focus();
    void act((owner) => removePrompt(owner, row.id), 'Saved prompt removed.');
  }

  function load(row: SavedPrompt): void {
    void act((owner) => {
      const latest = savedPrompts(owner).find(({ id }) => id === row.id);
      if (latest === undefined) throw new Error('This saved prompt was removed.');
      if (!onInsert(latest.text)) throw new Error('This prompt would exceed the draft limit.');
    }, 'Saved prompt inserted.');
  }
</script>

<details bind:this={box} ontoggle={(event) => { open = event.currentTarget.open; void read(); }}>
  <summary><CodeIcon name={open ? 'chevron-down' : 'chevron-right'} />Saved prompts</summary>
  {#if open}
    <div class="saved">
      <FormButton size="sm" fill disabled={key === null || draft.trim() === ''} aria-disabled={busy}
        onclick={() => { const chosen = draft; void act((owner) => savePrompt(owner, chosen), 'Draft text saved.'); }}>Save draft text</FormButton>
      {#if busy}<p role="status">Checking saved prompts…</p>{/if}
      {#if notice !== ''}<p role="alert">{notice}</p>{/if}
      {#if readFailed}<FormButton size="sm" onclick={retry}>Try again</FormButton>{/if}
      {#if status !== ''}<p role="status">{status}</p>{/if}
      {#if saved.length === 0 && key !== null && !busy && notice === ''}<p>No saved prompts.</p>{/if}
      <ul aria-label="Saved prompt text">
        {#each saved as row, index (row.id)}
          <li>
            <p class="prompt">{row.text}</p>
            <div class="actions">
              <FormButton size="sm" aria-label={'Insert saved prompt ' + (index + 1)} aria-disabled={busy} onclick={() => load(row)}>Insert</FormButton>
              <FormButton size="sm" tone="ghost" aria-label={'Remove saved prompt ' + (index + 1)} aria-disabled={busy} onclick={() => prune(row)}>Remove</FormButton>
            </div>
          </li>
        {/each}
      </ul>
    </div>
  {/if}
</details>

<style>
  details { font-size: var(--code-text-body); min-inline-size: 0; }
  summary {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding-inline: var(--space-2);
    min-block-size: var(--control-sm);
    border-radius: var(--radius-md);
    cursor: pointer;
  }
  summary::-webkit-details-marker { display: none; }
  summary:hover { background: var(--surface-hover); }
  summary:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }
  .saved, ul { display: grid; gap: var(--space-2); }
  .saved { padding: var(--space-2); max-block-size: 15rem; overflow: auto; }
  ul { margin: 0; padding: 0; list-style: none; }
  li { padding-block-start: var(--space-2); border-block-start: var(--border-thin) solid var(--border-subtle); }
  p { margin: 0; overflow-wrap: anywhere; font-size: var(--text-sm); color: var(--code-quiet-text); }
  .prompt { max-block-size: 5rem; overflow: auto; white-space: pre-wrap; color: var(--text); }
  .actions { display: flex; flex-wrap: wrap; gap: var(--space-1); margin-block-start: var(--space-2); }
</style>
