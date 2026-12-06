<script lang="ts">
  import { onDestroy, tick } from 'svelte';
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
  let notice = $state('');
  let status = $state('');
  let box = $state<HTMLDetailsElement>();

  async function read(): Promise<void> {
    if (!open || busy) return;
    busy = true;
    notice = '';
    status = '';
    try {
      const current = await scope();
      if (!open || !active) return;
      key = current;
      saved = current === null ? [] : savedPrompts(current);
      if (current === null) notice = 'Sign in to use saved prompts.';
    } catch {
      saved = [];
      notice = 'Could not read saved prompts on this device.';
    } finally {
      busy = false;
    }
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

  async function prune(row: SavedPrompt): Promise<void> {
    await act((owner) => removePrompt(owner, row.id), 'Saved prompt removed.');
    await tick();
    box?.querySelector('summary')?.focus();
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
  <summary>Saved prompts</summary>
  {#if open}
    <div class="saved">
      <button type="button" disabled={key === null || draft.trim() === ''} aria-disabled={busy}
        onclick={() => { const chosen = draft; void act((owner) => savePrompt(owner, chosen), 'Draft text saved.'); }}>Save draft text</button>
      {#if busy}<p role="status">Checking saved prompts…</p>{/if}
      {#if notice !== ''}<p role="alert">{notice}</p>{/if}
      {#if status !== ''}<p role="status">{status}</p>{/if}
      {#if saved.length === 0 && key !== null && !busy && notice === ''}<p>No saved prompts.</p>{/if}
      <ul aria-label="Saved prompt text">
        {#each saved as row, index (row.id)}
          <li>
            <p class="prompt">{row.text}</p>
            <button type="button" aria-label={'Insert saved prompt ' + (index + 1)} aria-disabled={busy} onclick={() => load(row)}>Insert</button>
            <button type="button" aria-label={'Remove saved prompt ' + (index + 1)} aria-disabled={busy} onclick={() => { void prune(row); }}>Remove</button>
          </li>
        {/each}
      </ul>
    </div>
  {/if}
</details>

<style>
  details { font-size: var(--code-text-meta); min-inline-size: 0; }
  summary { cursor: pointer; }
  .saved, ul { display: grid; gap: var(--space-1); }
  .saved { margin-block-start: var(--space-1); max-block-size: 15rem; overflow: auto; }
  ul { margin: 0; padding: 0; list-style: none; }
  li { padding-block-start: var(--space-1); border-block-start: var(--border-thin) solid var(--border-subtle); }
  p { margin: 0; overflow-wrap: anywhere; }
  .prompt { max-block-size: 5rem; overflow: auto; white-space: pre-wrap; }
</style>
