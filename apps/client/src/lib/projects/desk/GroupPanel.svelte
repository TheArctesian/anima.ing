<script lang="ts">
  import { popover } from '$lib/motion/roles/transitions';
  import GroupHead from '../groups/GroupHead.svelte';
  import type { ProjectGroups } from '../groups/groups.svelte';
  import type { SharedProjectGroups } from '../groups/shared.svelte';
  import type { GroupSection } from '../groups/view';
  import Chip from './Chip.svelte';
  import type { ProjectDrag } from './drag.svelte';

  interface Props {
    section: GroupSection & { readonly id: string };
    groups: ProjectGroups | SharedProjectGroups;
    drag: ProjectDrag;
    now: Date;
    /** The group was just made by a drop: its name field is open with the name selected (PRO-073). */
    naming: boolean;
    onNamed: () => void;
    onClose: () => void;
    /** The folder that the panel opens from. */
    from: Element | undefined;
  }

  const { section, groups, drag, now, naming, onNamed, onClose, from }: Props = $props();
  let name = $derived(section.title);
  let problem = $state('');
  const list = $derived(`group-panel-${section.id}`);

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const refused = name.trim() === section.title ? null : await groups.rename(section.id, name);
    problem = refused ?? '';
    if (refused === null) onNamed();
  }

  const selectAll = (field: HTMLInputElement) => {
    field.focus();
    field.select();
  };
</script>

<!-- An open folder (PRO-072): the group's projects as boxes, over the desk. A box dragged out of it onto the desk leaves
     the group; one dropped inside it joins the group (PRO-073). -->
<section class="panel material-overlay" aria-label={section.title} data-drop="folder" data-group={section.id} transition:popover={{ from }}>
  {#if naming}
    <form class="naming" onsubmit={(event) => void save(event)}>
      <input
        aria-label="Group name"
        bind:value={name}
        maxlength="60"
        {@attach selectAll}
        onkeydown={(event) => event.key === 'Escape' && onNamed()}
      />
      {#if problem !== ''}<p class="problem" role="alert">{problem}</p>{/if}
    </form>
  {:else}
    <GroupHead {groups} {section} open onToggle={onClose} controls={list} />
  {/if}
  <div class="chips" id={list}>
    {#each section.projects as project (project.id)}
      <Chip {project} group={section.id} {drag} {now} />
    {:else}
      <p class="none">No project in this group yet. Drag one here.</p>
    {/each}
  </div>
</section>

<style>
  .panel {
    position: absolute;
    inset-block-start: var(--space-4);
    inset-inline: 0;
    z-index: var(--layer-popover);
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    inline-size: min(100%, calc(var(--space-16) * 10));
    margin-inline: auto;
    padding: var(--space-5);
    border-radius: var(--radius-lg);
    --material-lift: var(--elevation-3);
  }

  .naming input {
    inline-size: 100%;
    padding: var(--space-1) var(--space-2);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-sm);
    background: var(--surface-sunken);
    color: var(--text);
    font: inherit;
    font-size: var(--text-md);
  }

  .naming input:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
  }

  .problem {
    margin: var(--space-1) 0 0;
    color: var(--status-down);
    font-size: var(--text-sm);
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .none {
    margin: 0;
    color: var(--text-tertiary);
    font-size: var(--text-sm);
  }
</style>
