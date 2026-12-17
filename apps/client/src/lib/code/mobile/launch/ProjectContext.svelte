<script lang="ts">
  import CodeIcon from '$lib/code/icons/CodeIcon.svelte';
  import type { StartTarget } from '../api';

  const { hubTarget, selected, machines, choose, canCreate, disabled, beginProject }: {
    hubTarget: { project: string; persistWorkspace?: true } | null;
    selected: StartTarget | null; machines: ReadonlyMap<string, string>;
    choose: () => void; canCreate: boolean; disabled: boolean; beginProject: () => void;
  } = $props();
</script>

    <div class="project-context">
      <button class="project-chip" type="button" aria-label="Project and access" onclick={choose}>
        <CodeIcon name="monitor" size="md" /><span>{hubTarget ? hubTarget.persistWorkspace ? 'Hub · Saved' : 'Hub' : selected === null ? 'Computer' : machines.get(selected.device) ?? 'Computer'}</span>
      </button>
      <button class="project-chip" type="button" aria-label="Choose project" onclick={choose}>
        <CodeIcon name="folder" size="md" /><span>{hubTarget ? hubTarget.project : selected === null ? 'Choose project' : selected.folder.split('/').filter(Boolean).at(-1)}</span>
      </button>
      {#if canCreate}
        <button class="project-chip" type="button" {disabled} onclick={beginProject}><CodeIcon name="plus" />New project</button>
      {/if}
    </div>

<style>
  .project-chip { max-inline-size: 60%; padding-inline: var(--space-3); display: inline-flex; align-items: center; gap: var(--space-2); min-block-size: var(--target-min-touch); border: 0; border-radius: var(--radius-pill); color: var(--text); background: var(--surface-raised); font: inherit; cursor: pointer; }
  .project-context { display: flex; flex-wrap: wrap; gap: var(--space-2); }
  .project-chip span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
</style>
