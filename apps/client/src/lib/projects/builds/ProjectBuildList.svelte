<script lang="ts">
  import ImageInspection from './recovery/ImageInspection.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import Notice from '$lib/states/Notice.svelte';
  import type { ProjectBuildList } from './list.svelte';
  import { jobStateWords, jobTone, recipeOf, targetOf } from './records';

  interface Props { list: ProjectBuildList }

  const { list }: Props = $props();
  const id = $props.id();
</script>

<div class="history">
  <h3>Build history</h3>
  <ul aria-label="Builds of this project">
  {#each list.builds as build (build.id)}
    {@const open = list.open === build.id}
    <li>
      <button type="button" class="row" aria-expanded={open} aria-controls={open ? `${id}-${build.id}` : undefined}
        onclick={() => void list.toggle(build.id)}>
        <span class="state" data-tone={jobTone(build.state)}>{jobStateWords(build.state)}</span>
        <span class="output">
          <strong>{recipeOf(build.build?.recipe)}</strong>
          {#if build.build?.version}<code>{build.build.version}</code>{/if}
          <span>{targetOf(build.build?.target)}</span>
        </span>
        <span class="revision">
          <code title={build.build?.commit}>{build.build?.commit.slice(0, 12) ?? '—'}</code>
          <time datetime={build.createdAt}>{new Date(build.createdAt).toLocaleString(undefined, { month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit' })}</time>
        </span>
        <span class="disclosure"><Icon name={open ? 'carbon:chevron-down' : 'carbon:chevron-right'} /></span>
        {#if build.reason || build.placement}
          <span class="where">{build.reason ? build.reason.replaceAll('_', ' ') : build.placement}</span>
        {/if}
      </button>
      {#if open}
        <div id={`${id}-${build.id}`} class="log">
          <div class="evidence">
            <div>
              <h4>{build.attempt === 0 ? 'No attempts recorded'
                : build.state === 'QUEUED' ? `Last attempt ${build.attempt}` : `Attempt ${build.attempt}`}</h4>
              <dl>
                <dt>Requested commit</dt>
                <dd>
                  {#if build.build?.commit}
                    <code>{build.build.commit.slice(0, 20)}<wbr />{build.build.commit.slice(20)}</code>
                  {:else}
                    Unavailable
                  {/if}
                </dd>
                <dt>Build ID</dt><dd><code>{build.id}</code></dd>
                <dt>Last assigned node</dt><dd><code>{build.deviceId ?? 'Not reported'}</code></dd>
              </dl>
            </div>
            <div>
              <h4>Timeline</h4>
              <dl>
                <dt>Queued</dt><dd><time datetime={build.createdAt}>{new Date(build.createdAt).toLocaleString()}</time></dd>
                {#if build.claimedAt}
                  <dt>Assigned</dt><dd><time datetime={build.claimedAt}>{new Date(build.claimedAt).toLocaleString()}</time></dd>
                {/if}
                {#if build.endedAt}
                  <dt>Ended</dt><dd><time datetime={build.endedAt}>{new Date(build.endedAt).toLocaleString()}</time></dd>
                {/if}
              </dl>
              {#if build.state === 'DONE' && build.build?.recipe === 'source_image_v1' && !list.canInspect(build)}
                <p>Image retention, source verification and deployment each need a separate check.</p>
              {:else if build.state === 'DONE' && build.build?.recipe === 'desktop_release'}
                <p>Publishing a release is a separate step.</p>
              {/if}
            </div>
          </div>
          {#if list.canInspect(build)}
            <ImageInspection job={build.id} attempt={build.attempt} />
          {/if}
          <div class="log-head">
            <h4>Job log</h4>
            {#if build.attempt > 1}<span>May include earlier attempts</span>{/if}
            <FormButton size="sm" tone="ghost" icon="carbon:renew" label="Refresh job log"
              busy={list.log === null && !list.logError} onclick={() => void list.readLog()} />
          </div>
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
    <li class="empty">Queued builds and their logs will appear here.</li>
  {/each}
  </ul>
</div>

<style>
  .history { container-type: inline-size; }
  h3 { margin: var(--space-2) 0 var(--space-3); font-size: var(--text-md); font-weight: var(--weight-medium); }
  ul { margin: 0; padding: 0; list-style: none; }
  li { border-block-start: var(--border-thin) solid var(--border-subtle); font-size: var(--text-sm); }
  .row {
    display: grid;
    grid-template-columns: 7rem minmax(0, 1fr) minmax(8rem, auto) auto;
    gap: var(--space-1) var(--space-3);
    align-items: center;
    inline-size: 100%;
    padding: var(--space-3) var(--space-2);
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: start;
    cursor: pointer;
  }
  .row:hover, .row[aria-expanded='true'] { background: var(--surface-hover); }
  .row:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }
  .state { display: flex; gap: var(--space-2); align-items: center; }
  .state::before {
    content: '';
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border-radius: var(--radius-pill);
    background: currentColor;
  }
  .output, .revision { display: flex; flex-wrap: wrap; gap: 0 var(--space-2); min-inline-size: 0; overflow-wrap: anywhere; }
  .output span, time { flex-basis: 100%; color: var(--text-secondary); }
  .output strong { font-weight: var(--weight-medium); font-size: var(--text-md); }
  .revision { text-align: end; justify-content: end; }
  .disclosure { display: flex; color: var(--text-secondary); }
  .where { grid-column: 2 / -1; color: var(--text-secondary); overflow-wrap: anywhere; }
  code { font-family: var(--font-mono); }
  .state[data-tone='up'] { color: var(--status-up-text); }
  .state[data-tone='down'] { color: var(--status-down-text); }
  .state[data-tone='warning'] { color: var(--status-warning-text); }
  .state[data-tone='unknown'] { color: var(--text-secondary); }
  .log {
    padding: var(--space-4);
    border-inline-start: var(--border-focus) solid var(--accent);
    background: var(--surface-raised);
  }
  .evidence { display: grid; grid-template-columns: minmax(0, 3fr) minmax(0, 2fr); gap: var(--space-4); }
  .log-head { display: flex; align-items: center; gap: var(--space-2); margin-block: var(--space-3) var(--space-1); }
  .log-head span { color: var(--text-secondary); }
  .log-head :global(button) { margin-inline-start: auto; }
  .log-head h4 { flex-shrink: 0; }
  h4 { margin: 0; font-size: var(--text-md); font-weight: var(--weight-medium); }
  dl { display: grid; grid-template-columns: auto minmax(0, 1fr); gap: var(--space-2) var(--space-3); margin: var(--space-2) 0 0; }
  dt { color: var(--text-secondary); }
  dd { margin: 0; overflow-wrap: anywhere; }
  @container (width < 46rem) {
    .evidence { grid-template-columns: minmax(0, 1fr); }
  }
  @container (width < 32rem) {
    dl { display: block; }
    dt { margin-block-start: var(--space-2); }
  }
  .log p, .empty { margin: 0; color: var(--text-tertiary); }
  .evidence p { margin-block-start: var(--space-2); color: var(--text-secondary); }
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

  @container (width < 32rem) {
    .row { grid-template-columns: minmax(0, 1fr) auto auto; padding-inline: 0; }
    .output { grid-area: 1 / 1; }
    .state { grid-area: 1 / 2; }
    .disclosure { grid-area: 1 / 3; }
    .revision, .where { grid-column: 1 / -1; justify-content: start; }
    time { flex-basis: auto; }
  }
</style>
