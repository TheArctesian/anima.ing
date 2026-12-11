<script lang="ts">
  import { resolve } from '$app/paths';
  import Icon from '$lib/icons/Icon.svelte';
  import type { Project } from '../api';
  import { lookReason } from '../tile';
  import { chipFacts } from './chip';
  import type { ProjectDrag } from './drag.svelte';
  import type { ProjectPreviews } from './previews.svelte';

  interface Props {
    project: Project;
    /** The group that holds the project, or null on the desk. */
    group: string | null;
    drag: ProjectDrag;
    now: Date;
    previews: ProjectPreviews;
  }

  const { project, group, drag, now, previews }: Props = $props();
  const facts = $derived(chipFacts(project, now));
  const image = $derived(previews.of(project));
  $effect(() => {
    void previews.want(project);
  });
  const look = $derived(lookReason(project) !== null);
  const target = $derived(drag.over?.kind === 'project' && drag.over.id === project.id && drag.dragging !== project.id);
</script>

<!-- One project as a small box with its image (PRO-074), as an application on iOS: a link to its page that the pointer
     can also drag onto a different box or folder (PRO-073). -->
<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the path comes from resolve(); the slug is the hub's and is encoded -->
<a href={`${resolve('/projects')}/${encodeURIComponent(project.slug)}`}
  class="chip"
  class:lifted={drag.dragging === project.id}
  class:target
  draggable="false"
  data-drop="project"
  data-project={project.id}
  data-group={group ?? undefined}
  {@attach drag.handle(project.id, group)}
>
  <span class="mark" class:look class:image={image !== null}>
    {#if image === null}<Icon name={facts.mark} size="lg" />{:else}<img src={image} alt="" draggable="false" />{/if}
    {#if facts.deployed}<span class="deployed" title="A place it deploys to is confirmed"></span>{/if}
  </span>
  <span class="name">{project.name}</span>
  <span class="line">{facts.line}</span>
</a>

<style>
  .chip {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-1);
    inline-size: calc(var(--space-16) * 1.75);
    padding: var(--space-2) var(--space-1);
    border-radius: var(--radius-lg);
    color: var(--text);
    text-decoration: none;
    touch-action: manipulation;
    user-select: none;
    -webkit-touch-callout: none;
  }

  .chip:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  .lifted {
    opacity: var(--opacity-disabled);
  }

  /* A logo that is too dark or too light for the surface brings its own tile (UI-014, MarkParts). */
  .mark {
    position: relative;
    display: grid;
    place-items: center;
    inline-size: var(--space-16);
    block-size: var(--space-16);
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
    box-shadow: var(--elevation-1);
    transition: scale var(--spring-snappy);
  }

  .mark :global(svg) {
    inline-size: 60%;
    block-size: 60%;
  }

  /* The custom social preview fills the box; its usual 2:1 shape is cut to the middle. */
  .mark.image {
    overflow: clip;
  }

  .mark img {
    inline-size: 100%;
    block-size: 100%;
    object-fit: cover;
  }

  .mark.look {
    box-shadow:
      var(--elevation-1),
      0 0 0 var(--border-focus) var(--status-warning);
  }

  .target .mark {
    box-shadow:
      var(--elevation-1),
      0 0 0 var(--border-focus) var(--accent);
    scale: 1.1;
  }

  .deployed {
    position: absolute;
    inset-block-start: calc(var(--space-1) * -1);
    inset-inline-end: calc(var(--space-1) * -1);
    inline-size: var(--space-3);
    block-size: var(--space-3);
    border: var(--border-thin) solid var(--surface-base);
    border-radius: var(--radius-pill);
    background: var(--status-up);
  }

  .name {
    max-inline-size: 100%;
    overflow: hidden;
    font-size: var(--text-sm);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .line {
    color: var(--text-tertiary);
    font-size: var(--text-xs);
    white-space: nowrap;
  }
</style>
