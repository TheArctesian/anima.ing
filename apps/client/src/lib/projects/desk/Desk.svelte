<script lang="ts">
  import { usePage } from '$lib/page/workspace/context';
  const panelPage = usePage();
  import { tick } from 'svelte';
  import { SvelteMap } from 'svelte/reactivity';
  import Notice from '$lib/states/Notice.svelte';
  import type { ProjectGroups } from '../groups/groups.svelte';
  import type { SharedProjectGroups } from '../groups/shared.svelte';
  import type { GroupSection } from '../groups/view';
  import Chip from './Chip.svelte';
  import { ProjectDrag } from './drag.svelte';
  import { dropOf, newGroupName, type DropTarget } from './drop';
  import Folder from './Folder.svelte';
  import GroupPanel from './GroupPanel.svelte';
  import type { ProjectPreviews } from './previews.svelte';

  interface Props {
    sections: readonly GroupSection[];
    groups: ProjectGroups | SharedProjectGroups;
    previews: ProjectPreviews;
  }

  const { sections, groups, previews }: Props = $props();
  const now = new Date();
  /** The time that the pointer may be out of an open folder, during a drag, before the folder closes. */
  const LEAVE_MS = 250;
  let openId = $state<string | null>(null);
  let naming = $state<string | null>(null);
  let refusal = $state<string | null>(null);
  const folders = $derived(sections.filter((section): section is GroupSection & { id: string } => section.id !== null));
  const loose = $derived(sections.find((section) => section.id === null)?.projects ?? []);
  const opened = $derived(folders.find((folder) => folder.id === openId));
  const places = new SvelteMap<string, HTMLElement>();
  const drag = new ProjectDrag({ drop, hold: (folder) => (openId = folder) });
  $effect(() => () => drag.destroy());

  /** Each drop sends the change that the select mode sends (PRO-060, PRO-063); a refused one changes nothing. */
  async function drop(project: string, from: string | null, target: DropTarget | null): Promise<boolean> {
    const change = dropOf(project, from, target);
    if (change.kind === 'none') return false;
    refusal = null;
    const problem = change.kind === 'create' ? await create(change.projects) : await put(project, change.group);
    refusal = problem;
    return problem === null;
  }

  async function create(projects: readonly string[]): Promise<string | null> {
    const name = newGroupName(groups.groups.map((group) => group.name));
    const problem = await groups.create(name, projects);
    const made = groups.groups.find((group) => group.name === name);
    if (problem === null && made !== undefined) {
      openId = made.id;
      naming = made.id;
    }
    return problem;
  }

  async function put(project: string, group: string | null): Promise<string | null> {
    const problem: unknown = await groups.put([project], group);
    return typeof problem === 'string' ? problem : null;
  }

  /** Focus goes back to the folder that the panel opened from, when the panel had it. */
  function close(): void {
    const folder = openId === null ? undefined : places.get(openId);
    const active = document.activeElement;
    const panel = active?.closest('.group-panel');
    openId = null;
    naming = null;
    if (!folder || !panel || panel.id !== folder.getAttribute('aria-controls') || !panel.closest('.desk')?.contains(folder)) return;
    // The list stays inert until Svelte applies the close. Respect focus moved elsewhere in the meantime.
    void tick().then(() => {
      if (openId !== null || !panelPage.active || !folder.isConnected) return;
      if (document.activeElement === active || document.activeElement === document.body) folder.focus();
    });
  }

  $effect(() => {
    if (drag.dragging === null || openId === null) return;
    const over = drag.over;
    const inside = (over?.kind === 'folder' && over.id === openId) || (over?.kind === 'project' && over.group === openId);
    if (inside) return;
    const leave = setTimeout(close, LEAVE_MS);
    return () => clearTimeout(leave);
  });

  const keep = (id: string) => (element: HTMLElement) => {
    places.set(id, element);
    return () => places.delete(id);
  };
</script>

<svelte:window onkeydown={(event) => panelPage.active && !event.isComposing && event.keyCode !== 229 && event.key === 'Escape' && openId !== null && drag.dragging === null && close()} />

<!-- The view by group as a desk (PRO-072): each group is a glass folder, each project in no group a loose box. Drag a box
     onto a box, a folder or the desk to group it (PRO-073); the select mode stays for the keyboard. -->
{#if refusal !== null}
  <Notice tone="error" title="The hub refused the change" line={`${refusal} Nothing moved.`} />
{/if}
<div class="desk" data-drop="desk">
  <!-- Behind an open folder the boxes take no focus; during a drag they stay targets (PRO-073). -->
  <ul class="items" aria-label="Groups and projects" inert={opened !== undefined && drag.dragging === null}>
    {#each folders as section (section.id)}
      <li><Folder {section} {drag} {now} {previews} open={openId === section.id} onOpen={() => (openId = section.id)} place={keep(section.id)} /></li>
    {/each}
    {#each loose as project (project.id)}
      <li class="loose"><Chip {project} group={null} {drag} {now} {previews} /></li>
    {/each}
  </ul>
  {#if opened !== undefined}
    <!-- During a drag the pointer passes through the scrim to the folders and boxes under it. -->
    <button type="button" class="scrim" class:passing={drag.dragging !== null} data-drop-pass aria-label="Close the group" tabindex="-1" onclick={close}></button>
    {#key opened.id}
      <GroupPanel section={opened} {groups} {drag} {now} {previews} naming={naming === opened.id} onNamed={() => (naming = null)} onClose={close} from={places.get(opened.id)} />
    {/key}
  {/if}
</div>

<style>
  .desk {
    position: relative;
    min-block-size: calc(var(--space-16) * 5);
  }

  .items {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(var(--space-16) * 3), 1fr));
    align-items: start;
    gap: var(--space-6) var(--space-4);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .loose {
    display: flex;
    justify-content: center;
  }

  .scrim {
    position: absolute;
    inset: 0;
    z-index: var(--layer-popover);
    padding: 0;
    border: 0;
    background: none;
    cursor: default;
  }

  .passing {
    pointer-events: none;
  }

  /* The copy of a box that follows the pointer, over each layer of the page. */
  :global(.drag-ghost) {
    z-index: var(--layer-toast);
    box-shadow: var(--elevation-3);
    border-radius: var(--radius-lg);
  }
</style>
