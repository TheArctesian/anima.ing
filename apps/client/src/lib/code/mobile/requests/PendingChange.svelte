<script lang="ts">
  import { changedFiles, total } from '../../panel/diff/patch';
  import type { PendingRequest } from '../transcript.svelte';

  const { request }: { request: PendingRequest } = $props();
</script>

<div class="request">
  <h3>{request.title}</h3>
  {#if request.subject !== ''}<pre>{request.subject}</pre>{/if}
  {#if request.diff !== ''}
    {@const files = changedFiles(request.diff)}
    {@const counts = total(files)}
    <details>
      <summary>View changes {#if files.length}<span class="counts">· +{counts.additions} −{counts.deletions}</span>{/if}</summary>
      {#each files as file (file)}
        <details>
          <summary>
            {#each file.path.split('/') as part, index (index)}{#if index > 0}/<wbr />{/if}{part}{/each}
            <span class="counts">· +{file.additions} −{file.deletions}</span>
          </summary>
          <pre>{file.patch}</pre>
        </details>
      {/each}
      {#if files.length}
        <details><summary>Full patch</summary><pre>{request.diff}</pre></details>
      {:else}
        <pre>{request.diff}</pre>
      {/if}
    </details>
  {/if}
</div>

<style>
  h3 { margin: 0 0 var(--space-2); font-size: var(--text-sm); font-weight: var(--weight-medium); }
  summary {
    min-block-size: var(--target-min-touch);
    margin-inline: calc(-1 * var(--space-2));
    padding: var(--border-focus) var(--space-1);
    scroll-margin-block: var(--space-1);
    line-height: var(--leading-tight);
    overflow-wrap: anywhere;
  }

  /* A wrapped path can fill the transcript scroll area. Reserve an extra pixel for fractional scroll positions. */
  summary:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(-1 * (var(--border-focus) + var(--border-thin)));
  }

  .counts { display: inline-block; max-inline-size: 100%; color: var(--text-secondary); }

  .request {
    margin-block-start: var(--space-3);
    padding-block-start: var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  pre {
    margin: var(--space-2) 0;
    font-family: var(--font-mono);
    font-size: var(--text-sm);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

</style>
