<script lang="ts">
  import CodeIcon from '$lib/code/icons/CodeIcon.svelte';
  import type { HubStart, StartTarget } from '../api';

  const id = $props.id();
  const { hubTarget, selected, machines, choose, canCreate, disabled, beginProject }: {
    hubTarget: HubStart | null;
    selected: StartTarget | null; machines: ReadonlyMap<string, string>;
    choose: () => void; canCreate: boolean; disabled: boolean; beginProject: () => void;
  } = $props();
  const machine = $derived(hubTarget ? ['Hub', hubTarget.accountName, hubTarget.persistWorkspace && 'Saved'].filter(Boolean).join(' · ') : selected === null ? 'Computer' : machines.get(selected.device) ?? 'Computer');
  const folder = $derived(hubTarget ? hubTarget.project : selected === null ? 'Choose project' : selected.folder.split('/').filter(Boolean).at(-1) ?? selected.folder);
</script>

{#snippet label(value: string)}
  {#each value.split(/(?=[A-Z])/u) as part, index (index)}{#if index > 0}<wbr />{/if}{part}{/each}
{/snippet}

<div class="project-context">
  <button class="project-chip" type="button" aria-label="Project and access" aria-describedby="{id}-machine" onclick={choose}>
    <CodeIcon name="monitor" size="md" /><span id="{id}-machine">{@render label(machine)}</span>
  </button>
  <button class="project-chip" type="button" aria-label="Choose project" aria-describedby="{id}-folder" onclick={choose}>
    <CodeIcon name="folder" size="md" /><span id="{id}-folder">{@render label(folder)}</span>
  </button>
  {#if canCreate}
    <button class="project-chip" type="button" {disabled} onclick={beginProject}><CodeIcon name="plus" /><span>New project</span></button>
  {/if}
</div>

<style>
  .project-context { container: launch-project / inline-size; display: flex; flex-wrap: wrap; gap: var(--space-2); }
  .project-chip {
    display: inline-flex;
    align-items: center;
    max-inline-size: 100%;
    min-inline-size: 0;
    min-block-size: var(--target-min-touch);
    gap: var(--space-2);
    padding: calc(var(--space-1) / 2) var(--space-3);
    border: 0;
    border-radius: calc(var(--target-min-touch) / 2);
    color: var(--text);
    background: var(--surface-raised);
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  .project-chip span { min-inline-size: 0; overflow-wrap: anywhere; text-wrap: balance; }

  /* When only one chip fits per line, give its label the rest of the row. */
  @container launch-project (inline-size < 14rem) {
    .project-chip {
      inline-size: 100%;
      gap: var(--space-1);
      padding-inline: min(var(--space-2), 4cqi);
      font-size: var(--text-sm);
    }
  }
</style>
