<script lang="ts">
  import SourceCode from '../../syntax/SourceCode.svelte';
  import CodeIcon from '$lib/code/icons/CodeIcon.svelte';
  import { changedFiles, total } from '../../panel/diff/patch';
  import type { PendingRequest } from '../transcript.svelte';

  const { request }: { request: PendingRequest } = $props();
</script>

{#snippet chevron()}
  <span class="chevron" aria-hidden="true"><CodeIcon name="chevron-right" /></span>
{/snippet}

{#snippet stats(additions: number, deletions: number)}
  <span class="counts">· <span class="added">+{additions}</span> <span class="removed">−{deletions}</span></span>
{/snippet}

<div class="request">
  <h3>{request.title}</h3>
  {#if request.subject !== ''}<pre>{request.subject}</pre>{/if}
  {#if request.diff !== ''}
    {@const files = changedFiles(request.diff)}
    {@const counts = total(files)}
    <details>
      <summary><span>{@render chevron()}View changes {#if files.length}{@render stats(counts.additions, counts.deletions)}{/if}</span></summary>
      {#each files as file (file)}
        <details>
          <summary>
            <span>{@render chevron()}{#each file.path.split('/') as part, index (index)}{#if index > 0}/<wbr />{/if}{part}{/each}
            {@render stats(file.additions, file.deletions)}</span>
          </summary>
          <pre><SourceCode text={file.patch} language="diff" /></pre>
        </details>
      {/each}
      {#if files.length}
        <details><summary><span>{@render chevron()}Full patch</span></summary><pre><SourceCode text={request.diff} language="diff" /></pre></details>
      {:else}
        <pre><SourceCode text={request.diff} language="diff" /></pre>
      {/if}
    </details>
  {/if}
</div>

<style>
  h3 { margin: 0 0 var(--space-2); font-size: var(--text-sm); font-weight: var(--weight-medium); }
  summary {
    display: flex;
    align-items: center;
    list-style: none;
    cursor: pointer;
    min-block-size: var(--target-min-touch);
    margin-inline: calc(-1 * var(--space-2));
    padding: var(--border-focus) var(--space-1);
    scroll-margin-block: var(--space-1);
    line-height: var(--leading-tight);
    overflow-wrap: anywhere;
  }

  summary::-webkit-details-marker { display: none; }

  /* Keep the summary itself as the touch target so WebKit tabs to the first file after a tap. */
  summary > span { pointer-events: none; }

  /* The chevron shares only the first line. Wrapped paths can use the whole width. */
  .chevron {
    display: inline-flex;
    vertical-align: middle;
    margin-inline-end: var(--space-1);
    color: var(--text-secondary);
    transition: transform var(--spring-snappy);
  }

  .chevron :global(.code-icon) {
    inline-size: min(var(--icon-sm), 24px);
    block-size: min(var(--icon-sm), 24px);
  }

  details[open] > summary > span > .chevron { transform: rotate(90deg); }

  /* A wrapped path can fill the transcript scroll area. Reserve an extra pixel for fractional scroll positions. */
  summary:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(-1 * (var(--border-focus) + var(--border-thin)));
  }

  .counts { display: inline-block; max-inline-size: 100%; color: var(--text-secondary); font-variant-numeric: tabular-nums; }
  .added { color: var(--status-up-text); }
  .removed { color: var(--status-down-text); }

  .request {
    margin-block-start: var(--space-3);
    padding-block-start: var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  pre :global(.patch) { pointer-events: none; }
  pre {
    margin: var(--space-2) 0;
    font-family: var(--font-mono);
    font-size: var(--text-sm);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

</style>
