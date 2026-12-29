<script lang="ts">
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import type { Attachment } from 'svelte/attachments';
  import Icon from '$lib/icons/Icon.svelte';
  import { chipFacts } from './chip';
  import type { ProjectDrag } from './drag.svelte';
  import type { ProjectPreviews } from './previews.svelte';
  import type { GroupSection } from '../groups/view';

  interface Props {
    section: GroupSection & { readonly id: string };
    drag: ProjectDrag;
    now: Date;
    previews: ProjectPreviews;
    open: boolean;
    onOpen: () => void;
    /** Keeps the folder's element, so that its group opens from it. */
    place: Attachment<HTMLElement>;
  }

  const { section, drag, now, previews, open, onOpen, place }: Props = $props();
  /** Nine places: with more projects the last place counts the rest. */
  const PLACES = 9;
  const shown = $derived(section.projects.length > PLACES ? section.projects.slice(0, PLACES - 1) : section.projects);
  const rest = $derived(section.projects.length - shown.length);
  const target = $derived(drag.dragging !== null && drag.over?.kind === 'folder' && drag.over.id === section.id);
  const count = $derived(section.projects.length);
  $effect(() => {
    for (const project of shown) void previews.want(project);
  });
</script>

<!-- A group as a glass folder (PRO-072): its projects show through the face as small boxes; a press opens it, and a
     project dropped on it joins the group (PRO-073). -->
<div class="folder" class:target data-drop="folder" data-group={section.id}>
  <button
    type="button"
    class="face material-panel"
    aria-expanded={open}
    aria-controls={`group-folder-${section.id}`}
    aria-label={`${section.title}, ${String(count)} ${count === 1 ? 'project' : 'projects'}`}
    onclick={onOpen}
    {@attach place}
  >
    {#each shown as project (project.id)}
      {@const image = previews.of(project)}
      <span class="mini">{#if image === null}<Icon name={chipFacts(project, now).mark} size="md" />{:else}<img src={image} alt="" draggable="false" />{/if}</span>
    {/each}
    {#if rest > 0}<span class="mini more">+{rest}</span>{/if}
  </button>
  <span class="label"><span class="name">{section.title}</span><span class="count"><Odometer value={count} /></span></span>
</div>

<style>
  .folder {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-inline-size: 0;
  }

  .face {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    grid-auto-rows: max-content;
    gap: var(--space-2);
    aspect-ratio: 1;
    padding: var(--space-3);
    border: 0;
    border-radius: var(--radius-lg);
    color: var(--text);
    cursor: pointer;
    transition: scale var(--spring-snappy);
  }

  .face:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  .target .face {
    box-shadow:
      var(--material-lift),
      0 0 0 var(--border-focus) var(--accent);
    scale: 1.04;
  }

  .mini {
    display: grid;
    place-items: center;
    aspect-ratio: 1;
    border-radius: var(--radius-md);
    background: var(--surface-base);
    box-shadow: var(--elevation-1);
  }

  .mini :global(svg) {
    inline-size: 60%;
    block-size: 60%;
  }

  .mini img {
    inline-size: 100%;
    block-size: 100%;
    border-radius: inherit;
    object-fit: cover;
  }

  .more {
    color: var(--text-tertiary);
    font-size: var(--text-xs);
    font-variant-numeric: tabular-nums;
  }

  .label {
    display: flex;
    justify-content: space-between;
    gap: var(--space-2);
    padding-inline: var(--space-1);
    font-size: var(--text-sm);
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .count {
    color: var(--text-tertiary);
    font-size: var(--text-xs);
    font-variant-numeric: tabular-nums;
  }
</style>
