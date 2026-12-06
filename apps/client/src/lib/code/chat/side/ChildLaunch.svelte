<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';

  const MAX_BRIEF = 16_384;
  const { live, parent, onOpen }: {
    live: LiveThreads;
    parent: string;
    onOpen: (child: string) => void;
  } = $props();
  let brief = $state('');
  let sent = $state<{ request: string; brief: string }>();
  let child = $state<string>();
  let pending = $state(false);
  let problem = $state('');

  async function start(): Promise<void> {
    if (pending || brief.trim() === '' || live.linked !== true) return;
    sent ??= { request: crypto.randomUUID(), brief };
    pending = true;
    problem = '';
    try {
      const result = await live.call({ call: 'start_child', parent, ...sent });
      if (result.ok && result.outcome.outcome === 'started') {
        child = result.outcome.thread;
        return;
      }
      problem = result.ok ? 'The runner did not confirm the child.' : result.words;
    } finally {
      pending = false;
    }
  }
</script>

<details class="child">
  <summary>Delegate to a child thread</summary>
  {#if child !== undefined}
    <p role="status">The delegated child has its own worktree.</p>
    <FormButton size="sm" onclick={() => { if (child !== undefined) onOpen(child); }}>Open child thread</FormButton>
  {:else}
    <p>The child uses this thread’s Codex model and permissions in a separate worktree from the project’s current checkout. Only the brief is sent.</p>
    <label>Child brief <textarea maxlength={MAX_BRIEF} rows="3" readonly={sent !== undefined} bind:value={brief}></textarea></label>
    {#if problem !== ''}<p role="alert">{problem}</p>{/if}
    <FormButton size="sm" disabled={pending || brief.trim() === '' || live.linked !== true} onclick={() => { void start(); }}>
      {pending ? 'Starting child…' : sent === undefined ? 'Start child thread' : 'Check the same request'}
    </FormButton>
  {/if}
</details>

<style>
  .child { color: var(--code-quiet-text); font-size: var(--code-text-meta); }
  summary { cursor: pointer; inline-size: fit-content; }
  p { margin-block: var(--space-1); }
  label { display: grid; gap: var(--space-1); margin-block: var(--space-2); }
  textarea {
    inline-size: 100%;
    background: var(--surface-raised);
    color: var(--text);
    font: inherit;
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    padding: var(--space-2);
  }
</style>
