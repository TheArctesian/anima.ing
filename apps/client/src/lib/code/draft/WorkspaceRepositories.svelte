<script lang="ts">
  import type { LocalProject } from '$lib/agent-threads/projects/projects';
  import type { ThreadDraft } from './thread-draft.svelte';

  const { projects, draft }: { projects: readonly LocalProject[]; draft: ThreadDraft } = $props();
</script>

<details class="repositories">
  <summary>Additional repositories{draft.repositories.length === 0 ? '' : ` (${String(draft.repositories.length)})`}</summary>
  <fieldset>
    <legend>Start a Codex thread with a separate worktree for each repository</legend>
    {#each projects as project (project.folder)}
      {@const selected = draft.repositories.includes(project.folder)}
      <label>
        <input type="checkbox" checked={selected}
          onchange={(event) => draft.chooseRepository(project.folder, event.currentTarget.checked)} />
        <span>{project.name}</span>
      </label>
    {/each}
  </fieldset>
</details>

<style>
  .repositories { margin-block-start: var(--space-2); font-size: var(--code-text-meta); color: var(--text-secondary); }
  summary { cursor: pointer; }
  fieldset { border: var(--border-thin) solid var(--border-subtle); margin-block-start: var(--space-2); max-block-size: 11rem; overflow: auto; text-align: start; }
  label { display: flex; align-items: center; gap: var(--space-2); padding-block: var(--space-1); }
</style>
