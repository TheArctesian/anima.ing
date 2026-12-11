<script lang="ts">
  import Notice from '$lib/states/Notice.svelte';
  import type { ProjectBuildList } from './list.svelte';
  import { jobStateWords, jobTone, recipeOf, targetOf } from './records';

  interface Props { list: ProjectBuildList }

  const { list }: Props = $props();
  const id = $props.id();
</script>

<ul aria-label="Builds of this project">
  <li class="row head" aria-hidden="true">
    <span>State</span><span>Recipe and target</span><span>Commit</span><span>Version</span><span>Where</span>
  </li>
  {#each list.builds as build (build.id)}
    {@const open = list.open === build.id}
    <li>
      <button type="button" class="row" aria-expanded={open} aria-controls={open ? `${id}-${build.id}` : undefined}
        onclick={() => void list.toggle(build.id)}>
        <span class="state" data-tone={jobTone(build.state)}>{jobStateWords(build.state)}</span>
        <span class="pair"><strong>{recipeOf(build.build?.recipe)}</strong><span>{targetOf(build.build?.target)}</span></span>
        <code title={build.build?.commit}>{build.build?.commit.slice(0, 12) ?? '—'}</code>
        <code>{build.build?.version ?? '—'}</code>
        <span class="where">{build.reason ? build.reason.replaceAll('_', ' ') : build.placement ?? ''}</span>
      </button>
      {#if open}
        <div id={`${id}-${build.id}`} class="log">
          {#if list.logError}
            <Notice tone="warning" title={list.logError} />
          {:else if list.log === null}
            <p>Reading the log…</p>
          {:else if list.log === ''}
            <p>This build has no log yet.</p>
          {:else}
            <pre aria-label="Build log">{list.log}</pre>
          {/if}
        </div>
      {/if}
    </li>
  {:else}
    <li class="empty">This project has no build yet.</li>
  {/each}
</ul>

<style>
  ul { margin: 0; padding: 0; list-style: none; border-block-end: var(--border-thin) solid var(--border-subtle); }
  li { border-block-start: var(--border-thin) solid var(--border-subtle); font-size: var(--text-sm); }
  .row {
    display: grid;
    grid-template-columns: minmax(6rem, 9rem) minmax(8rem, 12rem) minmax(7rem, 9rem) minmax(4rem, 6rem) minmax(0, 1fr);
    gap: var(--space-3);
    align-items: center;
    inline-size: 100%;
    padding-block: var(--space-3);
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: start;
  }
  button.row { cursor: pointer; }
  button.row:focus-visible { outline: var(--border-focus) solid var(--focus-ring); outline-offset: var(--border-focus); }
  .head { color: var(--text-tertiary); font-size: var(--text-xs); }
  .pair { display: grid; min-inline-size: 0; }
  .pair span, .where { color: var(--text-secondary); overflow-wrap: anywhere; }
  code { font-family: var(--font-mono); }
  .state[data-tone='up'] { color: var(--status-up-text); }
  .state[data-tone='down'] { color: var(--status-down-text); }
  .state[data-tone='warning'] { color: var(--status-warning-text); }
  .state[data-tone='unknown'] { color: var(--text-secondary); }
  .log { padding-block-end: var(--space-3); }
  .log p, .empty { margin: 0; color: var(--text-tertiary); }
  .empty { padding-block: var(--space-3); }
  pre {
    max-block-size: 24rem;
    margin: 0;
    padding: var(--space-3);
    overflow: auto;
    border-radius: var(--radius-md);
    background: var(--surface-sunken);
    font-family: var(--font-mono);
    font-size: var(--text-xs);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  @media (width < 48rem) {
    .row { grid-template-columns: 1fr 1fr; }
    .head { display: none; }
  }
</style>
